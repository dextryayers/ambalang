#ifndef AMBALANG_RUNTIME_C
#define AMBALANG_RUNTIME_C

#define _GNU_SOURCE
#include <ctype.h>
#include <errno.h>
#include <math.h>
#include <pthread.h>
#include <setjmp.h>
#include <stdarg.h>
#include <stdint.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include <time.h>

/* ============================================================
 * Ambalang runtime
 * Nilai dinamis, arena sederhana (nilai hidup sampai proses selesai),
 * pointer mentah dikelola manual lewat alokasi()/bebas().
 * ============================================================ */

typedef enum {
    AMBA_KOSONG = 0,
    AMBA_ANGKA,
    AMBA_DESIMAL,
    AMBA_LOGIKA,
    AMBA_TEKS,
    AMBA_LARIK,
    AMBA_OBJEK,
    AMBA_INSTANCE,
    AMBA_JANJI,
    AMBA_PENUNJUK
} AmbaKind;

typedef struct AmbaValue AmbaValue;
typedef struct AmbaString AmbaString;
typedef struct AmbaArray AmbaArray;
typedef struct AmbaMap AmbaMap;
typedef struct AmbaPromise AmbaPromise;
typedef struct AmbaPointer AmbaPointer;
typedef struct AmbaClass AmbaClass;
typedef struct AmbaInstance AmbaInstance;
typedef AmbaValue (*AmbaMethodFn)(AmbaValue self, int argc, AmbaValue *argv);

struct AmbaValue {
    AmbaKind kind;
    union {
        long long i;
        double d;
        int b;
        void *ptr;
    } as;
};

struct AmbaString {
    size_t len;
    const char *data;
};

struct AmbaArray {
    size_t len;
    size_t cap;
    AmbaValue *data;
};

typedef struct {
    char *key;
    size_t klen;
    AmbaValue value;
} AmbaMapEntry;

struct AmbaMap {
    size_t len;
    size_t cap;
    AmbaMapEntry *entries;
};

struct AmbaPointer {
    AmbaValue *cell;
    void *raw;
    int owned;
    int mutable;
};

struct AmbaPromise {
    pthread_t thread;
    int has_thread;
    pthread_mutex_t lock;
    int joined;
    int failed;
    AmbaValue value;
};

enum {
    AMBA_UMUM = 0,
    AMBA_PRIBADI = 1,
    AMBA_TERLINDUNGI = 2
};

typedef struct {
    const char *name;
    int access;
    int mutable;
} AmbaFieldMeta;

typedef struct {
    const char *name;
    int arity;
    int access;
    AmbaMethodFn fn;
} AmbaMethodMeta;

struct AmbaClass {
    const char *name;
    AmbaClass *parent;
    size_t field_count;
    const AmbaFieldMeta *fields;
    size_t method_count;
    const AmbaMethodMeta *methods;
};

struct AmbaInstance {
    AmbaClass *cls;
    AmbaMap fields;
};

/* ------------------------------------------------------------
 * Konstruktor nilai
 * ------------------------------------------------------------ */

static AmbaValue amba_null(void) {
    AmbaValue v;
    v.kind = AMBA_KOSONG;
    v.as.ptr = NULL;
    return v;
}

static AmbaValue amba_int(long long n) {
    AmbaValue v;
    v.kind = AMBA_ANGKA;
    v.as.i = n;
    return v;
}

static AmbaValue amba_des(double n) {
    AmbaValue v;
    v.kind = AMBA_DESIMAL;
    v.as.d = n;
    return v;
}

static AmbaValue amba_logika(int b) {
    AmbaValue v;
    v.kind = AMBA_LOGIKA;
    v.as.b = b ? 1 : 0;
    return v;
}

static AmbaValue amba_teks(AmbaString *s) {
    AmbaValue v;
    v.kind = AMBA_TEKS;
    v.as.ptr = s;
    return v;
}

static AmbaValue amba_teks_statis(AmbaString *s) {
    return amba_teks(s);
}

static AmbaValue amba_larik(AmbaArray *a) {
    AmbaValue v;
    v.kind = AMBA_LARIK;
    v.as.ptr = a;
    return v;
}

static AmbaValue amba_objek(AmbaMap *m) {
    AmbaValue v;
    v.kind = AMBA_OBJEK;
    v.as.ptr = m;
    return v;
}

static AmbaValue amba_instance(AmbaInstance *in) {
    AmbaValue v;
    v.kind = AMBA_INSTANCE;
    v.as.ptr = in;
    return v;
}

static AmbaValue amba_janji(AmbaPromise *p) {
    AmbaValue v;
    v.kind = AMBA_JANJI;
    v.as.ptr = p;
    return v;
}

static AmbaValue amba_penunjuk(AmbaPointer *p) {
    AmbaValue v;
    v.kind = AMBA_PENUNJUK;
    v.as.ptr = p;
    return v;
}

/* ------------------------------------------------------------
 * Kesalahan dan try/catch
 * ------------------------------------------------------------ */

typedef struct AmbaTryState {
    jmp_buf jb;
    struct AmbaTryState *prev;
} AmbaTryState;

static _Thread_local AmbaTryState *amba_try_top = NULL;
static _Thread_local AmbaValue amba_pending_error;
static _Thread_local int amba_pending_set = 0;

static AmbaValue amba_buf_to_text(const char *data, size_t len);
static void amba_fmt_value(char **out, size_t *out_len, AmbaValue v, int depth);
static void amba_print_value(FILE *f, AmbaValue v);

static void amba_try_push(AmbaTryState *st) {
    st->prev = amba_try_top;
    amba_try_top = st;
}

static void amba_try_pop(void) {
    if (amba_try_top != NULL) {
        amba_try_top = amba_try_top->prev;
    }
}

static AmbaValue amba_take_error(void) {
    amba_pending_set = 0;
    return amba_pending_error;
}

static void amba_report_uncaught(void) {
    fputs("Kesalahan ora ketangkep: ", stderr);
    amba_print_value(stderr, amba_pending_error);
    fputc('\n', stderr);
    fflush(stderr);
    exit(1);
}

static _Noreturn void amba_throw(AmbaValue v) {
    amba_pending_error = v;
    amba_pending_set = 1;
    if (amba_try_top != NULL) {
        longjmp(amba_try_top->jb, 1);
    }
    amba_report_uncaught();
    exit(1);
}

static _Noreturn void amba_rethrow(void) {
    if (amba_try_top != NULL) {
        longjmp(amba_try_top->jb, 1);
    }
    amba_report_uncaught();
    exit(1);
}

static _Noreturn void amba_throw_text(const char *fmt, ...) {
    char buf[1024];
    va_list ap;
    va_start(ap, fmt);
    vsnprintf(buf, sizeof(buf), fmt, ap);
    va_end(ap);
    amba_throw(amba_buf_to_text(buf, strlen(buf)));
}

static _Noreturn void amba_fatal(AmbaValue v) {
    fputs("Kesalahan fatal: ", stderr);
    amba_print_value(stderr, v);
    fputc('\n', stderr);
    fflush(stderr);
    exit(1);
}

static void amba_check_arity(const char *name, int got, int want) {
    if (got != want) {
        amba_throw_text("fungsi '%s' butuh %d argumen, diwenehi %d", name, want, got);
    }
}

/* ------------------------------------------------------------
 * Teks dan format
 * ------------------------------------------------------------ */

static AmbaString *amba_str_new(const char *data, size_t len) {
    AmbaString *s = (AmbaString *)malloc(sizeof(AmbaString));
    if (!s) {
        fputs("Kesalahan fatal: memori entek\n", stderr);
        exit(1);
    }
    char *copy = (char *)malloc(len + 1);
    if (!copy) {
        fputs("Kesalahan fatal: memori entek\n", stderr);
        exit(1);
    }
    if (len > 0 && data != NULL) {
        memcpy(copy, data, len);
    }
    copy[len] = '\0';
    s->len = len;
    s->data = copy;
    return s;
}

static AmbaString *amba_str_cstr(const char *s) {
    return amba_str_new(s, strlen(s));
}

static AmbaValue amba_buf_to_text(const char *data, size_t len) {
    return amba_teks(amba_str_new(data, len));
}

static AmbaValue amba_text(const char *s) {
    return amba_teks(amba_str_cstr(s));
}

typedef struct {
    char *data;
    size_t len;
    size_t cap;
} AmbaBuf;

static void amba_buf_reserve(AmbaBuf *b, size_t extra) {
    if (b->len + extra + 1 <= b->cap) {
        return;
    }
    size_t cap = b->cap == 0 ? 64 : b->cap;
    while (cap < b->len + extra + 1) {
        cap *= 2;
    }
    char *p = (char *)realloc(b->data, cap);
    if (!p) {
        fputs("Kesalahan fatal: memori entek\n", stderr);
        exit(1);
    }
    b->data = p;
    b->cap = cap;
}

static void amba_buf_put(AmbaBuf *b, const char *s, size_t n) {
    amba_buf_reserve(b, n);
    if (n > 0) {
        memcpy(b->data + b->len, s, n);
        b->len += n;
    }
    b->data[b->len] = '\0';
}

static void amba_buf_puts(AmbaBuf *b, const char *s) {
    amba_buf_put(b, s, strlen(s));
}

static void amba_buf_putc(AmbaBuf *b, char c) {
    amba_buf_put(b, &c, 1);
}

static void amba_buf_printf(AmbaBuf *b, const char *fmt, ...) {
    char tmp[256];
    va_list ap;
    va_start(ap, fmt);
    int n = vsnprintf(tmp, sizeof(tmp), fmt, ap);
    va_end(ap);
    if (n < 0) {
        return;
    }
    if ((size_t)n < sizeof(tmp)) {
        amba_buf_put(b, tmp, (size_t)n);
        return;
    }
    char *big = (char *)malloc((size_t)n + 1);
    if (!big) {
        fputs("Kesalahan fatal: memori entek\n", stderr);
        exit(1);
    }
    va_start(ap, fmt);
    vsnprintf(big, (size_t)n + 1, fmt, ap);
    va_end(ap);
    amba_buf_put(b, big, (size_t)n);
    free(big);
}

static void amba_fmt_float(AmbaBuf *b, double d) {
    if (isnan(d)) {
        amba_buf_puts(b, "nan");
        return;
    }
    if (isinf(d)) {
        amba_buf_puts(b, d < 0 ? "-inf" : "inf");
        return;
    }
    char tmp[64];
    snprintf(tmp, sizeof(tmp), "%.15g", d);
    amba_buf_puts(b, tmp);
    if (strchr(tmp, '.') == NULL && strchr(tmp, 'e') == NULL &&
        strchr(tmp, 'E') == NULL && strchr(tmp, 'n') == NULL &&
        strchr(tmp, 'i') == NULL) {
        amba_buf_puts(b, ".0");
    }
}

static void amba_fmt_value(char **out, size_t *out_len, AmbaValue v, int depth) {
    AmbaBuf b = {0};
    switch (v.kind) {
    case AMBA_KOSONG:
        amba_buf_puts(&b, "kosong");
        break;
    case AMBA_ANGKA:
        amba_buf_printf(&b, "%lld", v.as.i);
        break;
    case AMBA_DESIMAL:
        amba_fmt_float(&b, v.as.d);
        break;
    case AMBA_LOGIKA:
        amba_buf_puts(&b, v.as.b ? "iyo" : "ora");
        break;
    case AMBA_TEKS: {
        AmbaString *s = (AmbaString *)v.as.ptr;
        if (s != NULL) {
            amba_buf_put(&b, s->data, s->len);
        }
        break;
    }
    case AMBA_LARIK: {
        AmbaArray *a = (AmbaArray *)v.as.ptr;
        if (depth > 6) {
            amba_buf_puts(&b, "[...]");
            break;
        }
        amba_buf_putc(&b, '[');
        for (size_t i = 0; a != NULL && i < a->len; i++) {
            if (i > 0) {
                amba_buf_puts(&b, ", ");
            }
            char *sub = NULL;
            size_t sub_len = 0;
            amba_fmt_value(&sub, &sub_len, a->data[i], depth + 1);
            amba_buf_put(&b, sub, sub_len);
            free(sub);
        }
        amba_buf_putc(&b, ']');
        break;
    }
    case AMBA_OBJEK: {
        AmbaMap *m = (AmbaMap *)v.as.ptr;
        if (depth > 6) {
            amba_buf_puts(&b, "{...}");
            break;
        }
        amba_buf_putc(&b, '{');
        for (size_t i = 0; m != NULL && i < m->len; i++) {
            if (i > 0) {
                amba_buf_puts(&b, ", ");
            }
            amba_buf_put(&b, m->entries[i].key, m->entries[i].klen);
            amba_buf_puts(&b, ": ");
            char *sub = NULL;
            size_t sub_len = 0;
            amba_fmt_value(&sub, &sub_len, m->entries[i].value, depth + 1);
            amba_buf_put(&b, sub, sub_len);
            free(sub);
        }
        amba_buf_putc(&b, '}');
        break;
    }
    case AMBA_INSTANCE: {
        AmbaInstance *in = (AmbaInstance *)v.as.ptr;
        if (depth > 6) {
            amba_buf_puts(&b, "...");
            break;
        }
        amba_buf_puts(&b, in != NULL && in->cls != NULL ? in->cls->name : "?");
        amba_buf_putc(&b, '{');
        for (size_t i = 0; in != NULL && i < in->fields.len; i++) {
            if (i > 0) {
                amba_buf_puts(&b, ", ");
            }
            amba_buf_put(&b, in->fields.entries[i].key, in->fields.entries[i].klen);
            amba_buf_puts(&b, ": ");
            char *sub = NULL;
            size_t sub_len = 0;
            amba_fmt_value(&sub, &sub_len, in->fields.entries[i].value, depth + 1);
            amba_buf_put(&b, sub, sub_len);
            free(sub);
        }
        amba_buf_putc(&b, '}');
        break;
    }
    case AMBA_JANJI:
        amba_buf_puts(&b, "<janji>");
        break;
    case AMBA_PENUNJUK:
        amba_buf_printf(&b, "<penunjuk %p>", v.as.ptr);
        break;
    default:
        amba_buf_puts(&b, "<nilai>");
        break;
    }
    if (b.data == NULL) {
        b.data = (char *)malloc(1);
        if (!b.data) {
            fputs("Kesalahan fatal: memori entek\n", stderr);
            exit(1);
        }
        b.data[0] = '\0';
    }
    *out = b.data;
    *out_len = b.len;
}

static void amba_print_value(FILE *f, AmbaValue v) {
    char *out = NULL;
    size_t len = 0;
    amba_fmt_value(&out, &len, v, 0);
    if (len > 0) {
        fwrite(out, 1, len, f);
    }
    free(out);
}

static AmbaValue amba_to_text(AmbaValue v) {
    if (v.kind == AMBA_TEKS) {
        return v;
    }
    char *out = NULL;
    size_t len = 0;
    amba_fmt_value(&out, &len, v, 0);
    AmbaValue r = amba_buf_to_text(out, len);
    free(out);
    return r;
}

static int amba_truthy(AmbaValue v) {
    switch (v.kind) {
    case AMBA_KOSONG:
        return 0;
    case AMBA_ANGKA:
        return v.as.i != 0;
    case AMBA_DESIMAL:
        return v.as.d != 0.0;
    case AMBA_LOGIKA:
        return v.as.b != 0;
    case AMBA_TEKS: {
        AmbaString *s = (AmbaString *)v.as.ptr;
        return s != NULL && s->len > 0;
    }
    case AMBA_LARIK: {
        AmbaArray *a = (AmbaArray *)v.as.ptr;
        return a != NULL && a->len > 0;
    }
    case AMBA_OBJEK: {
        AmbaMap *m = (AmbaMap *)v.as.ptr;
        return m != NULL && m->len > 0;
    }
    case AMBA_INSTANCE:
    case AMBA_JANJI:
        return 1;
    case AMBA_PENUNJUK: {
        AmbaPointer *p = (AmbaPointer *)v.as.ptr;
        return p != NULL && (p->cell != NULL || p->raw != NULL);
    }
    default:
        return 0;
    }
}

/* ------------------------------------------------------------
 * Larik dan objek
 * ------------------------------------------------------------ */

static AmbaArray *amba_arr_new(void) {
    AmbaArray *a = (AmbaArray *)malloc(sizeof(AmbaArray));
    if (!a) {
        amba_throw_text("memori entek");
    }
    a->len = 0;
    a->cap = 0;
    a->data = NULL;
    return a;
}

static void amba_arr_reserve(AmbaArray *a, size_t need) {
    if (need <= a->cap) {
        return;
    }
    size_t cap = a->cap == 0 ? 8 : a->cap;
    while (cap < need) {
        cap *= 2;
    }
    AmbaValue *p = (AmbaValue *)realloc(a->data, cap * sizeof(AmbaValue));
    if (!p) {
        amba_throw_text("memori entek");
    }
    a->data = p;
    a->cap = cap;
}

static void amba_arr_push_raw(AmbaArray *a, AmbaValue v) {
    amba_arr_reserve(a, a->len + 1);
    a->data[a->len++] = v;
}

static AmbaMap *amba_map_new(void) {
    AmbaMap *m = (AmbaMap *)malloc(sizeof(AmbaMap));
    if (!m) {
        amba_throw_text("memori entek");
    }
    m->len = 0;
    m->cap = 0;
    m->entries = NULL;
    return m;
}

static AmbaValue *amba_map_get(AmbaMap *m, const char *key, size_t klen) {
    if (m == NULL) {
        return NULL;
    }
    for (size_t i = 0; i < m->len; i++) {
        if (m->entries[i].klen == klen &&
            memcmp(m->entries[i].key, key, klen) == 0) {
            return &m->entries[i].value;
        }
    }
    return NULL;
}

static void amba_map_set(AmbaMap *m, const char *key, size_t klen, AmbaValue v) {
    AmbaValue *slot = amba_map_get(m, key, klen);
    if (slot != NULL) {
        *slot = v;
        return;
    }
    if (m->len == m->cap) {
        size_t cap = m->cap == 0 ? 8 : m->cap * 2;
        AmbaMapEntry *p = (AmbaMapEntry *)realloc(m->entries, cap * sizeof(AmbaMapEntry));
        if (!p) {
            amba_throw_text("memori entek");
        }
        m->entries = p;
        m->cap = cap;
    }
    char *copy = (char *)malloc(klen + 1);
    if (!copy) {
        amba_throw_text("memori entek");
    }
    memcpy(copy, key, klen);
    copy[klen] = '\0';
    m->entries[m->len].key = copy;
    m->entries[m->len].klen = klen;
    m->entries[m->len].value = v;
    m->len++;
}

static int64_t amba_as_index(AmbaValue v, const char *what) {
    if (v.kind != AMBA_ANGKA) {
        amba_throw_text("%s kudu angka", what);
    }
    return (int64_t)v.as.i;
}

static AmbaValue *amba_arr_slot(AmbaArray *a, int64_t idx, int for_write) {
    if (idx < 0) {
        idx += (int64_t)a->len;
    }
    if (idx < 0) {
        amba_throw_text("indeks larik metu saka wates");
    }
    if (for_write) {
        if ((size_t)idx >= a->len) {
            size_t old = a->len;
            amba_arr_reserve(a, (size_t)idx + 1);
            for (size_t i = old; i <= (size_t)idx; i++) {
                a->data[i] = amba_null();
            }
            a->len = (size_t)idx + 1;
        }
    } else if ((size_t)idx >= a->len) {
        amba_throw_text("indeks larik metu saka wates");
    }
    return &a->data[idx];
}

static AmbaValue amba_index_get(AmbaValue obj, AmbaValue idx) {
    if (obj.kind == AMBA_LARIK) {
        AmbaArray *a = (AmbaArray *)obj.as.ptr;
        return *amba_arr_slot(a, amba_as_index(idx, "indeks larik"), 0);
    }
    if (obj.kind == AMBA_TEKS) {
        AmbaString *s = (AmbaString *)obj.as.ptr;
        int64_t i = amba_as_index(idx, "indeks teks");
        if (i < 0) {
            i += (int64_t)s->len;
        }
        if (i < 0 || (size_t)i >= s->len) {
            amba_throw_text("indeks teks metu saka wates");
        }
        return amba_buf_to_text(s->data + i, 1);
    }
    if (obj.kind == AMBA_OBJEK) {
        if (idx.kind != AMBA_TEKS) {
            amba_throw_text("kunci objek kudu teks");
        }
        AmbaString *k = (AmbaString *)idx.as.ptr;
        AmbaValue *slot = amba_map_get((AmbaMap *)obj.as.ptr, k->data, k->len);
        return slot != NULL ? *slot : amba_null();
    }
    amba_throw_text("nilai ora bisa diindeks");
}

static AmbaValue amba_index_set(AmbaValue obj, AmbaValue idx, AmbaValue val) {
    if (obj.kind == AMBA_LARIK) {
        AmbaArray *a = (AmbaArray *)obj.as.ptr;
        *amba_arr_slot(a, amba_as_index(idx, "indeks larik"), 1) = val;
        return val;
    }
    if (obj.kind == AMBA_OBJEK) {
        if (idx.kind != AMBA_TEKS) {
            amba_throw_text("kunci objek kudu teks");
        }
        AmbaString *k = (AmbaString *)idx.as.ptr;
        amba_map_set((AmbaMap *)obj.as.ptr, k->data, k->len, val);
        return val;
    }
    amba_throw_text("nilai ora bisa diindeks");
}

static AmbaValue *amba_index_cell(AmbaValue obj, AmbaValue idx) {
    if (obj.kind == AMBA_LARIK) {
        AmbaArray *a = (AmbaArray *)obj.as.ptr;
        return amba_arr_slot(a, amba_as_index(idx, "indeks larik"), 1);
    }
    if (obj.kind == AMBA_OBJEK) {
        if (idx.kind != AMBA_TEKS) {
            amba_throw_text("kunci objek kudu teks");
        }
        AmbaString *k = (AmbaString *)idx.as.ptr;
        AmbaValue *slot = amba_map_get((AmbaMap *)obj.as.ptr, k->data, k->len);
        if (slot == NULL) {
            amba_map_set((AmbaMap *)obj.as.ptr, k->data, k->len, amba_null());
            slot = amba_map_get((AmbaMap *)obj.as.ptr, k->data, k->len);
        }
        return slot;
    }
    amba_throw_text("nilai ora bisa dijupuk alamate");
}

static AmbaValue amba_new_array(void) {
    return amba_larik(amba_arr_new());
}

static AmbaValue amba_new_object(void) {
    return amba_objek(amba_map_new());
}

static AmbaValue amba_object_set(AmbaValue obj, const char *key, size_t klen,
                                 AmbaValue val) {
    if (obj.kind != AMBA_OBJEK) {
        amba_throw_text("object_set butuh objek");
    }
    amba_map_set((AmbaMap *)obj.as.ptr, key, klen, val);
    return val;
}

static AmbaValue amba_len(AmbaValue v) {
    if (v.kind == AMBA_TEKS) {
        return amba_int((long long)((AmbaString *)v.as.ptr)->len);
    }
    if (v.kind == AMBA_LARIK) {
        return amba_int((long long)((AmbaArray *)v.as.ptr)->len);
    }
    if (v.kind == AMBA_OBJEK) {
        return amba_int((long long)((AmbaMap *)v.as.ptr)->len);
    }
    if (v.kind == AMBA_INSTANCE) {
        return amba_int((long long)((AmbaInstance *)v.as.ptr)->fields.len);
    }
    amba_throw_text("dawa() butuh teks, larik, utawa objek");
}

static AmbaValue amba_push(AmbaValue arr, AmbaValue val) {
    if (arr.kind != AMBA_LARIK) {
        amba_throw_text("dorong() butuh larik");
    }
    amba_arr_push_raw((AmbaArray *)arr.as.ptr, val);
    return arr;
}

static AmbaValue amba_pop(AmbaValue arr) {
    if (arr.kind != AMBA_LARIK) {
        amba_throw_text("buang() butuh larik");
    }
    AmbaArray *a = (AmbaArray *)arr.as.ptr;
    if (a->len == 0) {
        return amba_null();
    }
    return a->data[--a->len];
}

static AmbaValue amba_keys(AmbaValue obj) {
    AmbaArray *out = amba_arr_new();
    if (obj.kind == AMBA_OBJEK) {
        AmbaMap *m = (AmbaMap *)obj.as.ptr;
        for (size_t i = 0; i < m->len; i++) {
            amba_arr_push_raw(out, amba_buf_to_text(m->entries[i].key, m->entries[i].klen));
        }
    } else if (obj.kind == AMBA_INSTANCE) {
        AmbaInstance *in = (AmbaInstance *)obj.as.ptr;
        for (size_t i = 0; i < in->fields.len; i++) {
            amba_arr_push_raw(out, amba_buf_to_text(in->fields.entries[i].key,
                                                   in->fields.entries[i].klen));
        }
    } else {
        amba_throw_text("kunci() butuh objek");
    }
    return amba_larik(out);
}

static long long amba_iter_len(AmbaValue v) {
    if (v.kind == AMBA_LARIK) {
        return (long long)((AmbaArray *)v.as.ptr)->len;
    }
    if (v.kind == AMBA_TEKS) {
        return (long long)((AmbaString *)v.as.ptr)->len;
    }
    if (v.kind == AMBA_OBJEK) {
        return (long long)((AmbaMap *)v.as.ptr)->len;
    }
    amba_throw_text("kanggo ... ing butuh larik, teks, utawa objek");
}

static AmbaValue amba_iter_key(AmbaValue v, long long i) {
    if (v.kind == AMBA_LARIK || v.kind == AMBA_TEKS) {
        return amba_int(i);
    }
    if (v.kind == AMBA_OBJEK) {
        AmbaMap *m = (AmbaMap *)v.as.ptr;
        if (i < 0 || (size_t)i >= m->len) {
            amba_throw_text("indeks iterasi metu saka wates");
        }
        return amba_buf_to_text(m->entries[i].key, m->entries[i].klen);
    }
    amba_throw_text("iterasi kunci ora didhukung");
}

static AmbaValue amba_iter_value(AmbaValue v, long long i) {
    if (v.kind == AMBA_LARIK) {
        AmbaArray *a = (AmbaArray *)v.as.ptr;
        if (i < 0 || (size_t)i >= a->len) {
            amba_throw_text("indeks iterasi metu saka wates");
        }
        return a->data[i];
    }
    if (v.kind == AMBA_TEKS) {
        AmbaString *s = (AmbaString *)v.as.ptr;
        if (i < 0 || (size_t)i >= s->len) {
            amba_throw_text("indeks iterasi metu saka wates");
        }
        return amba_buf_to_text(s->data + i, 1);
    }
    if (v.kind == AMBA_OBJEK) {
        return amba_iter_key(v, i);
    }
    amba_throw_text("iterasi nilai ora didhukung");
}

static AmbaValue amba_iter_pair(AmbaValue v, long long i) {
    if (v.kind == AMBA_OBJEK) {
        AmbaMap *m = (AmbaMap *)v.as.ptr;
        if (i < 0 || (size_t)i >= m->len) {
            amba_throw_text("indeks iterasi metu saka wates");
        }
        return m->entries[i].value;
    }
    return amba_iter_value(v, i);
}

static AmbaValue amba_range(AmbaValue start, AmbaValue end, int inclusive) {
    if (start.kind != AMBA_ANGKA || end.kind != AMBA_ANGKA) {
        amba_throw_text("range .. butuh angka");
    }
    long long a = start.as.i;
    long long b = end.as.i + (inclusive ? 1 : 0);
    AmbaArray *out = amba_arr_new();
    for (long long i = a; i < b; i++) {
        amba_arr_push_raw(out, amba_int(i));
    }
    return amba_larik(out);
}

static int64_t amba_slice_bound(AmbaValue v, int64_t len, int64_t dflt) {
    int64_t n = v.kind == AMBA_KOSONG ? dflt : amba_as_index(v, "wates slice");
    if (n < 0) {
        n += len;
    }
    if (n < 0) {
        n = 0;
    }
    if (n > len) {
        n = len;
    }
    return n;
}

static AmbaValue amba_slice(AmbaValue obj, AmbaValue start, AmbaValue end, int inclusive) {
    if (obj.kind == AMBA_LARIK) {
        AmbaArray *a = (AmbaArray *)obj.as.ptr;
        int64_t len = (int64_t)a->len;
        int64_t from = amba_slice_bound(start, len, 0);
        int64_t to = amba_slice_bound(end, len, len);
        if (inclusive && to < len) {
            to++;
        }
        if (to < from) {
            to = from;
        }
        AmbaArray *out = amba_arr_new();
        for (int64_t i = from; i < to; i++) {
            amba_arr_push_raw(out, a->data[i]);
        }
        return amba_larik(out);
    }
    if (obj.kind == AMBA_TEKS) {
        AmbaString *s = (AmbaString *)obj.as.ptr;
        int64_t len = (int64_t)s->len;
        int64_t from = amba_slice_bound(start, len, 0);
        int64_t to = amba_slice_bound(end, len, len);
        if (inclusive && to < len) {
            to++;
        }
        if (to < from) {
            to = from;
        }
        return amba_buf_to_text(s->data + from, (size_t)(to - from));
    }
    amba_throw_text("slice butuh larik utawa teks");
}

/* ------------------------------------------------------------
 * Konversi dan pemeriksaan tipe
 * ------------------------------------------------------------ */

static const char *amba_kind_name(AmbaValue v) {
    switch (v.kind) {
    case AMBA_KOSONG: return "kosong";
    case AMBA_ANGKA: return "angka";
    case AMBA_DESIMAL: return "desimal";
    case AMBA_LOGIKA: return "logika";
    case AMBA_TEKS: return "teks";
    case AMBA_LARIK: return "larik";
    case AMBA_OBJEK: return "objek";
    case AMBA_INSTANCE: {
        AmbaInstance *in = (AmbaInstance *)v.as.ptr;
        return in != NULL && in->cls != NULL ? in->cls->name : "instance";
    }
    case AMBA_JANJI: return "janji";
    case AMBA_PENUNJUK: return "penunjuk";
    default: return "?";
    }
}

static AmbaValue amba_type_of(AmbaValue v) {
    return amba_text(amba_kind_name(v));
}

static int amba_is_subclass(AmbaClass *c, AmbaClass *base) {
    for (; c != NULL; c = c->parent) {
        if (c == base) {
            return 1;
        }
    }
    return 0;
}

static int amba_value_has_type(AmbaValue v, const char *type, AmbaClass *cls) {
    if (cls != NULL) {
        return v.kind == AMBA_INSTANCE &&
               amba_is_subclass(((AmbaInstance *)v.as.ptr)->cls, cls);
    }
    if (strcmp(type, "kosong") == 0) return v.kind == AMBA_KOSONG;
    if (strcmp(type, "angka") == 0) return v.kind == AMBA_ANGKA;
    if (strcmp(type, "desimal") == 0) return v.kind == AMBA_DESIMAL;
    if (strcmp(type, "logika") == 0) return v.kind == AMBA_LOGIKA;
    if (strcmp(type, "teks") == 0) return v.kind == AMBA_TEKS;
    if (strcmp(type, "larik") == 0) return v.kind == AMBA_LARIK;
    if (strcmp(type, "objek") == 0) return v.kind == AMBA_OBJEK;
    if (strcmp(type, "janji") == 0) return v.kind == AMBA_JANJI;
    if (strcmp(type, "penunjuk") == 0) return v.kind == AMBA_PENUNJUK;
    if (strcmp(type, "pinjaman") == 0) return v.kind == AMBA_PENUNJUK;
    return 0;
}

static void amba_check_type(AmbaValue v, const char *type, AmbaClass *cls, const char *what) {
    if (!amba_value_has_type(v, type, cls)) {
        amba_throw_text("%s kudu %s, dudu %s", what, type, amba_kind_name(v));
    }
}

static AmbaValue amba_default_value(const char *type) {
    if (strcmp(type, "angka") == 0) return amba_int(0);
    if (strcmp(type, "desimal") == 0) return amba_des(0.0);
    if (strcmp(type, "logika") == 0) return amba_logika(0);
    if (strcmp(type, "teks") == 0) return amba_teks(amba_str_cstr(""));
    if (strcmp(type, "larik") == 0) return amba_larik(amba_arr_new());
    if (strcmp(type, "objek") == 0) return amba_objek(amba_map_new());
    return amba_null();
}

static long long amba_text_to_int(AmbaString *s, const char *what) {
    errno = 0;
    char *end = NULL;
    long long n = strtoll(s->data, &end, 10);
    while (end != NULL && *end != '\0' && isspace((unsigned char)*end)) {
        end++;
    }
    if (errno != 0 || end == s->data || end == NULL || *end != '\0') {
        amba_throw_text("%s ora bisa dikonversi dadi angka", what);
    }
    return n;
}

static double amba_text_to_double(AmbaString *s, const char *what) {
    errno = 0;
    char *end = NULL;
    double n = strtod(s->data, &end);
    while (end != NULL && *end != '\0' && isspace((unsigned char)*end)) {
        end++;
    }
    if (errno != 0 || end == s->data || end == NULL || *end != '\0') {
        amba_throw_text("%s ora bisa dikonversi dadi desimal", what);
    }
    return n;
}

static AmbaValue amba_cast(AmbaValue v, const char *type, AmbaClass *cls, int checked) {
    if (cls != NULL) {
        if (amba_value_has_type(v, type, cls)) {
            return v;
        }
        amba_throw_text("nilai dudu turunan %s", type);
    }
    if (checked) {
        amba_check_type(v, type, NULL, "nilai");
        return v;
    }
    if (strcmp(type, "angka") == 0) {
        switch (v.kind) {
        case AMBA_ANGKA: return v;
        case AMBA_DESIMAL: return amba_int((long long)v.as.d);
        case AMBA_LOGIKA: return amba_int(v.as.b ? 1 : 0);
        case AMBA_TEKS: return amba_int(amba_text_to_int((AmbaString *)v.as.ptr, "teks"));
        case AMBA_KOSONG: return amba_int(0);
        default: amba_throw_text("nilai %s ora bisa dadi angka", amba_kind_name(v));
        }
    }
    if (strcmp(type, "desimal") == 0) {
        switch (v.kind) {
        case AMBA_DESIMAL: return v;
        case AMBA_ANGKA: return amba_des((double)v.as.i);
        case AMBA_LOGIKA: return amba_des(v.as.b ? 1.0 : 0.0);
        case AMBA_TEKS: return amba_des(amba_text_to_double((AmbaString *)v.as.ptr, "teks"));
        case AMBA_KOSONG: return amba_des(0.0);
        default: amba_throw_text("nilai %s ora bisa dadi desimal", amba_kind_name(v));
        }
    }
    if (strcmp(type, "teks") == 0) {
        return amba_to_text(v);
    }
    if (strcmp(type, "logika") == 0) {
        return amba_logika(amba_truthy(v));
    }
    if (strcmp(type, "larik") == 0) {
        if (v.kind == AMBA_LARIK) {
            return v;
        }
        if (v.kind == AMBA_TEKS) {
            AmbaString *s = (AmbaString *)v.as.ptr;
            AmbaArray *a = amba_arr_new();
            for (size_t i = 0; i < s->len; i++) {
                amba_arr_push_raw(a, amba_buf_to_text(s->data + i, 1));
            }
            return amba_larik(a);
        }
        amba_throw_text("nilai %s ora bisa dadi larik", amba_kind_name(v));
    }
    if (strcmp(type, "objek") == 0) {
        if (v.kind == AMBA_OBJEK) {
            return v;
        }
        amba_throw_text("nilai %s ora bisa dadi objek", amba_kind_name(v));
    }
    if (strcmp(type, "kosong") == 0) {
        return amba_null();
    }
    if (strcmp(type, "janji") == 0) {
        if (v.kind == AMBA_JANJI) {
            return v;
        }
        amba_throw_text("nilai %s dudu janji", amba_kind_name(v));
    }
    if (strcmp(type, "penunjuk") == 0 || strcmp(type, "pinjaman") == 0) {
        if (v.kind == AMBA_PENUNJUK) {
            return v;
        }
        amba_throw_text("nilai %s dudu %s", amba_kind_name(v), type);
    }
    amba_throw_text("tipe '%s' ora dingerteni", type);
}

/* ------------------------------------------------------------
 * Operator
 * ------------------------------------------------------------ */

static int amba_is_num(AmbaValue v) {
    return v.kind == AMBA_ANGKA || v.kind == AMBA_DESIMAL;
}

static double amba_number(AmbaValue v, const char *op) {
    if (v.kind == AMBA_ANGKA) return (double)v.as.i;
    if (v.kind == AMBA_DESIMAL) return v.as.d;
    amba_throw_text("operasi %s butuh angka", op);
}

static long long amba_integer(AmbaValue v, const char *op) {
    if (v.kind == AMBA_ANGKA) return v.as.i;
    if (v.kind == AMBA_LOGIKA) return v.as.b ? 1 : 0;
    amba_throw_text("operasi %s butuh angka bulat", op);
}

static AmbaValue amba_op_add(AmbaValue a, AmbaValue b) {
    if (a.kind == AMBA_TEKS || b.kind == AMBA_TEKS) {
        AmbaValue ta = amba_to_text(a);
        AmbaValue tb = amba_to_text(b);
        AmbaString *sa = (AmbaString *)ta.as.ptr;
        AmbaString *sb = (AmbaString *)tb.as.ptr;
        AmbaString *out = (AmbaString *)malloc(sizeof(AmbaString));
        if (!out) {
            amba_throw_text("memori entek");
        }
        size_t len = sa->len + sb->len;
        char *data = (char *)malloc(len + 1);
        if (!data) {
            amba_throw_text("memori entek");
        }
        memcpy(data, sa->data, sa->len);
        memcpy(data + sa->len, sb->data, sb->len);
        data[len] = '\0';
        out->len = len;
        out->data = data;
        return amba_teks(out);
    }
    if (a.kind == AMBA_LARIK && b.kind == AMBA_LARIK) {
        AmbaArray *x = (AmbaArray *)a.as.ptr;
        AmbaArray *y = (AmbaArray *)b.as.ptr;
        AmbaArray *out = amba_arr_new();
        for (size_t i = 0; i < x->len; i++) amba_arr_push_raw(out, x->data[i]);
        for (size_t i = 0; i < y->len; i++) amba_arr_push_raw(out, y->data[i]);
        return amba_larik(out);
    }
    if (!amba_is_num(a) || !amba_is_num(b)) {
        amba_throw_text("operasi + butuh angka, teks, utawa larik");
    }
    if (a.kind == AMBA_ANGKA && b.kind == AMBA_ANGKA) {
        return amba_int((long long)((unsigned long long)a.as.i + (unsigned long long)b.as.i));
    }
    return amba_des(amba_number(a, "+") + amba_number(b, "+"));
}

static AmbaValue amba_op_sub(AmbaValue a, AmbaValue b) {
    if (!amba_is_num(a) || !amba_is_num(b)) {
        amba_throw_text("operasi - butuh angka");
    }
    if (a.kind == AMBA_ANGKA && b.kind == AMBA_ANGKA) {
        return amba_int((long long)((unsigned long long)a.as.i - (unsigned long long)b.as.i));
    }
    return amba_des(amba_number(a, "-") - amba_number(b, "-"));
}

static AmbaValue amba_op_mul(AmbaValue a, AmbaValue b) {
    if (!amba_is_num(a) || !amba_is_num(b)) {
        amba_throw_text("operasi * butuh angka");
    }
    if (a.kind == AMBA_ANGKA && b.kind == AMBA_ANGKA) {
        return amba_int((long long)((unsigned long long)a.as.i * (unsigned long long)b.as.i));
    }
    return amba_des(amba_number(a, "*") * amba_number(b, "*"));
}

static AmbaValue amba_op_div(AmbaValue a, AmbaValue b) {
    if (!amba_is_num(a) || !amba_is_num(b)) {
        amba_throw_text("operasi / butuh angka");
    }
    if (a.kind == AMBA_ANGKA && b.kind == AMBA_ANGKA) {
        if (b.as.i == 0) {
            amba_throw_text("pembagian karo nol");
        }
        if (a.as.i == INT64_MIN && b.as.i == -1) {
            return amba_int(INT64_MIN);
        }
        return amba_int(a.as.i / b.as.i);
    }
    double d = amba_number(b, "/");
    if (d == 0.0) {
        amba_throw_text("pembagian karo nol");
    }
    return amba_des(amba_number(a, "/") / d);
}

static AmbaValue amba_op_mod(AmbaValue a, AmbaValue b) {
    if (!amba_is_num(a) || !amba_is_num(b)) {
        amba_throw_text("operasi %% butuh angka");
    }
    if (a.kind == AMBA_ANGKA && b.kind == AMBA_ANGKA) {
        if (b.as.i == 0) {
            amba_throw_text("modulo karo nol");
        }
        return amba_int(a.as.i % b.as.i);
    }
    double d = amba_number(b, "%");
    if (d == 0.0) {
        amba_throw_text("modulo karo nol");
    }
    return amba_des(fmod(amba_number(a, "%"), d));
}

static AmbaValue amba_op_pow(AmbaValue a, AmbaValue b) {
    if (!amba_is_num(a) || !amba_is_num(b)) {
        amba_throw_text("operasi ** butuh angka");
    }
    if (a.kind == AMBA_ANGKA && b.kind == AMBA_ANGKA && b.as.i >= 0) {
        uint64_t base = (uint64_t)a.as.i;
        uint64_t exp = (uint64_t)b.as.i;
        uint64_t out = 1;
        while (exp > 0) {
            if (exp & 1) out *= base;
            base *= base;
            exp >>= 1;
        }
        return amba_int((long long)out);
    }
    return amba_des(pow(amba_number(a, "**"), amba_number(b, "**")));
}

static AmbaValue amba_op_neg(AmbaValue a) {
    if (a.kind == AMBA_ANGKA) {
        return amba_int((long long)(0ULL - (unsigned long long)a.as.i));
    }
    if (a.kind == AMBA_DESIMAL) {
        return amba_des(-a.as.d);
    }
    amba_throw_text("operasi - butuh angka");
}

static AmbaValue amba_op_not(AmbaValue a) {
    return amba_logika(!amba_truthy(a));
}

static AmbaValue amba_op_bitnot(AmbaValue a) {
    return amba_int(~amba_integer(a, "~"));
}

static int amba_equal(AmbaValue a, AmbaValue b) {
    if (amba_is_num(a) && amba_is_num(b)) {
        if (a.kind == AMBA_ANGKA && b.kind == AMBA_ANGKA) return a.as.i == b.as.i;
        return amba_number(a, "==") == amba_number(b, "==");
    }
    if (a.kind != b.kind) {
        return 0;
    }
    switch (a.kind) {
    case AMBA_KOSONG:
        return 1;
    case AMBA_LOGIKA:
        return a.as.b == b.as.b;
    case AMBA_TEKS: {
        AmbaString *x = (AmbaString *)a.as.ptr;
        AmbaString *y = (AmbaString *)b.as.ptr;
        return x->len == y->len && memcmp(x->data, y->data, x->len) == 0;
    }
    default:
        return a.as.ptr == b.as.ptr;
    }
}

static int amba_compare(AmbaValue a, AmbaValue b, const char *op) {
    if (amba_is_num(a) && amba_is_num(b)) {
        double x = amba_number(a, op);
        double y = amba_number(b, op);
        if (strcmp(op, "<") == 0) return x < y;
        if (strcmp(op, "<=") == 0) return x <= y;
        if (strcmp(op, ">") == 0) return x > y;
        return x >= y;
    }
    if (a.kind == AMBA_TEKS && b.kind == AMBA_TEKS) {
        AmbaString *x = (AmbaString *)a.as.ptr;
        AmbaString *y = (AmbaString *)b.as.ptr;
        size_t n = x->len < y->len ? x->len : y->len;
        int c = memcmp(x->data, y->data, n);
        if (c == 0) {
            if (x->len < y->len) c = -1;
            else if (x->len > y->len) c = 1;
        }
        if (strcmp(op, "<") == 0) return c < 0;
        if (strcmp(op, "<=") == 0) return c <= 0;
        if (strcmp(op, ">") == 0) return c > 0;
        return c >= 0;
    }
    amba_throw_text("operasi %s butuh angka utawa teks", op);
}

static AmbaValue amba_op_eq(AmbaValue a, AmbaValue b) {
    return amba_logika(amba_equal(a, b));
}

static AmbaValue amba_op_ne(AmbaValue a, AmbaValue b) {
    return amba_logika(!amba_equal(a, b));
}

static AmbaValue amba_contains(AmbaValue container, AmbaValue needle) {
    if (container.kind == AMBA_LARIK) {
        AmbaArray *a = (AmbaArray *)container.as.ptr;
        for (size_t i = 0; i < a->len; i++) {
            if (amba_equal(a->data[i], needle)) {
                return amba_logika(1);
            }
        }
        return amba_logika(0);
    }
    if (container.kind == AMBA_OBJEK) {
        if (needle.kind != AMBA_TEKS) {
            return amba_logika(0);
        }
        AmbaString *s = (AmbaString *)needle.as.ptr;
        return amba_logika(
            amba_map_get((AmbaMap *)container.as.ptr, s->data, s->len) != NULL);
    }
    if (container.kind == AMBA_TEKS) {
        if (needle.kind != AMBA_TEKS) {
            amba_throw_text("operasi 'ing' ing teks butuh teks");
        }
        AmbaString *hay = (AmbaString *)container.as.ptr;
        AmbaString *part = (AmbaString *)needle.as.ptr;
        if (part->len == 0) {
            return amba_logika(1);
        }
        return amba_logika(
            memmem(hay->data, hay->len, part->data, part->len) != NULL);
    }
    amba_throw_text("operasi 'ing' butuh larik, teks, utawa objek");
}

static AmbaValue amba_op_lt(AmbaValue a, AmbaValue b) {
    return amba_logika(amba_compare(a, b, "<"));
}

static AmbaValue amba_op_le(AmbaValue a, AmbaValue b) {
    return amba_logika(amba_compare(a, b, "<="));
}

static AmbaValue amba_op_gt(AmbaValue a, AmbaValue b) {
    return amba_logika(amba_compare(a, b, ">"));
}

static AmbaValue amba_op_ge(AmbaValue a, AmbaValue b) {
    return amba_logika(amba_compare(a, b, ">="));
}

static AmbaValue amba_op_band(AmbaValue a, AmbaValue b) {
    return amba_int(amba_integer(a, "&") & amba_integer(b, "&"));
}

static AmbaValue amba_op_bor(AmbaValue a, AmbaValue b) {
    return amba_int(amba_integer(a, "|") | amba_integer(b, "|"));
}

static AmbaValue amba_op_bxor(AmbaValue a, AmbaValue b) {
    return amba_int(amba_integer(a, "^") ^ amba_integer(b, "^"));
}

static AmbaValue amba_op_shl(AmbaValue a, AmbaValue b) {
    long long sh = amba_integer(b, "<<");
    if (sh < 0 || sh > 63) {
        amba_throw_text("shift metu saka wates");
    }
    return amba_int((long long)((unsigned long long)amba_integer(a, "<<") << sh));
}

static AmbaValue amba_op_shr(AmbaValue a, AmbaValue b) {
    long long sh = amba_integer(b, ">>");
    if (sh < 0 || sh > 63) {
        amba_throw_text("shift metu saka wates");
    }
    return amba_int((long long)((unsigned long long)amba_integer(a, ">>") >> sh));
}

/* ------------------------------------------------------------
 * I/O
 * ------------------------------------------------------------ */

static void amba_print(int argc, AmbaValue *argv, int newline) {
    for (int i = 0; i < argc; i++) {
        if (i > 0) fputc(' ', stdout);
        amba_print_value(stdout, argv[i]);
    }
    if (newline) fputc('\n', stdout);
    fflush(stdout);
}

static AmbaValue amba_input(int argc, AmbaValue *argv) {
    if (argc > 0) {
        amba_print_value(stdout, argv[0]);
        fflush(stdout);
    }
    char *line = NULL;
    size_t cap = 0;
    ssize_t n = getline(&line, &cap, stdin);
    if (n < 0) {
        free(line);
        return amba_null();
    }
    while (n > 0 && (line[n - 1] == '\n' || line[n - 1] == '\r')) {
        n--;
    }
    AmbaValue v = amba_buf_to_text(line, (size_t)n);
    free(line);
    return v;
}

static AmbaValue amba_sleep(AmbaValue ms) {
    long long n = amba_integer(ms, "sabar");
    if (n < 0) n = 0;
    struct timespec ts;
    ts.tv_sec = n / 1000;
    ts.tv_nsec = (n % 1000) * 1000000LL;
    nanosleep(&ts, NULL);
    return amba_null();
}

/* ------------------------------------------------------------
 * Pointer dan memori mentah
 * ------------------------------------------------------------ */

static AmbaValue amba_pointer_cell(AmbaValue *cell, int mutable) {
    AmbaPointer *p = (AmbaPointer *)malloc(sizeof(AmbaPointer));
    if (!p) {
        amba_throw_text("memori entek");
    }
    p->cell = cell;
    p->raw = NULL;
    p->owned = 0;
    p->mutable = mutable != 0;
    return amba_penunjuk(p);
}

static AmbaValue amba_alokasi(AmbaValue n) {
    long long size = amba_integer(n, "alokasi");
    if (size < 0) {
        amba_throw_text("ukuran alokasi ora kena negatif");
    }
    if (size == 0) size = 1;
    void *raw = calloc((size_t)size, 1);
    if (!raw) {
        amba_throw_text("alokasi gagal: memori entek");
    }
    AmbaPointer *p = (AmbaPointer *)malloc(sizeof(AmbaPointer));
    if (!p) {
        free(raw);
        amba_throw_text("memori entek");
    }
    p->cell = NULL;
    p->raw = raw;
    p->owned = 1;
    p->mutable = 1;
    return amba_penunjuk(p);
}

static AmbaValue amba_deref(AmbaValue ptr) {
    if (ptr.kind != AMBA_PENUNJUK) {
        amba_throw_text("referensi() butuh penunjuk");
    }
    AmbaPointer *p = (AmbaPointer *)ptr.as.ptr;
    if (p == NULL || p->cell == NULL) {
        amba_throw_text("penunjuk iki ora nunjuk menyang variabel");
    }
    return *p->cell;
}

static AmbaValue amba_write_ptr(AmbaValue ptr, AmbaValue val) {
    if (ptr.kind != AMBA_PENUNJUK) {
        amba_throw_text("tulis() butuh penunjuk");
    }
    AmbaPointer *p = (AmbaPointer *)ptr.as.ptr;
    if (p == NULL || p->cell == NULL) {
        amba_throw_text("penunjuk iki ora nunjuk menyang variabel");
    }
    if (!p->mutable) {
        amba_throw_text("pinjaman iki ora kena ditulisi");
    }
    *p->cell = val;
    return val;
}

static AmbaValue amba_free_ptr(AmbaValue ptr) {
    if (ptr.kind != AMBA_PENUNJUK) {
        amba_throw_text("bebas() butuh penunjuk");
    }
    AmbaPointer *p = (AmbaPointer *)ptr.as.ptr;
    if (p != NULL && p->owned && p->raw != NULL) {
        free(p->raw);
        p->raw = NULL;
        p->owned = 0;
    }
    return amba_null();
}

/* ------------------------------------------------------------
 * Promise / async
 * ------------------------------------------------------------ */

static AmbaValue amba_promise_resolved(AmbaValue v) {
    AmbaPromise *p = (AmbaPromise *)calloc(1, sizeof(AmbaPromise));
    if (!p) {
        amba_throw_text("memori entek");
    }
    pthread_mutex_init(&p->lock, NULL);
    p->has_thread = 0;
    p->joined = 1;
    p->failed = 0;
    p->value = v;
    return amba_janji(p);
}

typedef struct {
    AmbaPromise *promise;
    AmbaValue (*body)(int, AmbaValue *);
    int argc;
    AmbaValue *argv;
} AmbaTask;

static void *amba_async_thread(void *arg) {
    AmbaTask *task = (AmbaTask *)arg;
    AmbaPromise *p = task->promise;
    AmbaTryState state;
    if (setjmp(state.jb) == 0) {
        amba_try_push(&state);
        AmbaValue r = task->body(task->argc, task->argv);
        amba_try_pop();
        p->value = r;
        p->failed = 0;
    } else {
        amba_try_pop();
        p->value = amba_take_error();
        p->failed = 1;
    }
    free(task->argv);
    free(task);
    return NULL;
}

static AmbaValue amba_async_start(AmbaValue (*body)(int, AmbaValue *), int argc,
                                  AmbaValue *argv) {
    AmbaPromise *p = (AmbaPromise *)calloc(1, sizeof(AmbaPromise));
    if (!p) {
        amba_throw_text("memori entek");
    }
    pthread_mutex_init(&p->lock, NULL);
    p->has_thread = 1;
    p->joined = 0;
    p->failed = 0;
    AmbaTask *task = (AmbaTask *)calloc(1, sizeof(AmbaTask));
    if (!task) {
        amba_throw_text("memori entek");
    }
    task->promise = p;
    task->body = body;
    task->argc = argc;
    task->argv = (AmbaValue *)malloc(sizeof(AmbaValue) * (size_t)(argc > 0 ? argc : 1));
    if (!task->argv) {
        amba_throw_text("memori entek");
    }
    if (argc > 0) {
        memcpy(task->argv, argv, sizeof(AmbaValue) * (size_t)argc);
    }
    int rc = pthread_create(&p->thread, NULL, amba_async_thread, task);
    if (rc != 0) {
        free(task->argv);
        free(task);
        amba_throw_text("gagal nggawe thread async");
    }
    return amba_janji(p);
}

static AmbaValue amba_await(AmbaValue v) {
    if (v.kind != AMBA_JANJI) {
        return v;
    }
    AmbaPromise *p = (AmbaPromise *)v.as.ptr;
    if (p == NULL) {
        return amba_null();
    }
    if (p->has_thread) {
        pthread_mutex_lock(&p->lock);
        if (!p->joined) {
            pthread_join(p->thread, NULL);
            p->joined = 1;
        }
        pthread_mutex_unlock(&p->lock);
    }
    if (p->failed) {
        p->failed = 0;
        amba_throw(p->value);
    }
    return p->value;
}

/* ------------------------------------------------------------
 * Kelas dan objek
 * ------------------------------------------------------------ */

static AmbaFieldMeta *amba_find_field_meta(AmbaClass *cls, const char *name,
                                           AmbaClass **declaring) {
    for (AmbaClass *c = cls; c != NULL; c = c->parent) {
        for (size_t i = 0; i < c->field_count; i++) {
            if (strcmp(c->fields[i].name, name) == 0) {
                if (declaring) *declaring = c;
                return (AmbaFieldMeta *)&c->fields[i];
            }
        }
    }
    return NULL;
}

static AmbaMethodMeta *amba_find_method_meta(AmbaClass *cls, const char *name,
                                             AmbaClass **declaring) {
    for (AmbaClass *c = cls; c != NULL; c = c->parent) {
        for (size_t i = 0; i < c->method_count; i++) {
            if (strcmp(c->methods[i].name, name) == 0) {
                if (declaring) *declaring = c;
                return (AmbaMethodMeta *)&c->methods[i];
            }
        }
    }
    return NULL;
}

static void amba_check_access(int access, AmbaClass *declaring, AmbaClass *caller,
                              const char *what, const char *name) {
    if (access == AMBA_UMUM) return;
    if (access == AMBA_PRIBADI) {
        if (caller != declaring) {
            amba_throw_text("%s '%s' iku pribadi", what, name);
        }
        return;
    }
    if (access == AMBA_TERLINDUNGI) {
        if (caller == NULL || !amba_is_subclass(caller, declaring)) {
            amba_throw_text("%s '%s' iku terlindungi", what, name);
        }
        return;
    }
}

static AmbaValue amba_new_instance(AmbaClass *cls) {
    AmbaInstance *in = (AmbaInstance *)malloc(sizeof(AmbaInstance));
    if (!in) {
        amba_throw_text("memori entek");
    }
    in->cls = cls;
    in->fields = *amba_map_new();
    return amba_instance(in);
}

static AmbaClass *amba_instance_class(AmbaValue inst) {
    if (inst.kind != AMBA_INSTANCE) {
        return NULL;
    }
    return ((AmbaInstance *)inst.as.ptr)->cls;
}

static AmbaValue *amba_instance_slot(AmbaValue inst, const char *name, int create) {
    AmbaInstance *in = (AmbaInstance *)inst.as.ptr;
    AmbaValue *slot = amba_map_get(&in->fields, name, strlen(name));
    if (slot == NULL && create) {
        amba_map_set(&in->fields, name, strlen(name), amba_null());
        slot = amba_map_get(&in->fields, name, strlen(name));
    }
    return slot;
}

static void amba_init_field(AmbaValue inst, const char *name, AmbaValue val) {
    if (inst.kind != AMBA_INSTANCE) {
        amba_throw_text("inisialisasi field mung kanggo instance");
    }
    amba_instance_slot(inst, name, 1);
    AmbaValue *slot = amba_instance_slot(inst, name, 1);
    *slot = val;
}

static AmbaValue amba_field_get(AmbaValue obj, const char *name, AmbaClass *caller) {
    if (obj.kind == AMBA_OBJEK) {
        AmbaMap *m = (AmbaMap *)obj.as.ptr;
        AmbaValue *slot = amba_map_get(m, name, strlen(name));
        return slot != NULL ? *slot : amba_null();
    }
    if (obj.kind != AMBA_INSTANCE) {
        amba_throw_text("field '%s' mung ana ing objek/instance", name);
    }
    AmbaClass *declaring = NULL;
    AmbaFieldMeta *meta = amba_find_field_meta(((AmbaInstance *)obj.as.ptr)->cls, name, &declaring);
    if (meta == NULL) {
        amba_throw_text("field '%s' ora ana", name);
    }
    amba_check_access(meta->access, declaring, caller, "field", name);
    AmbaValue *slot = amba_instance_slot(obj, name, 0);
    return slot != NULL ? *slot : amba_null();
}

static AmbaValue amba_field_set(AmbaValue obj, const char *name, AmbaValue val,
                                AmbaClass *caller) {
    if (obj.kind == AMBA_OBJEK) {
        amba_map_set((AmbaMap *)obj.as.ptr, name, strlen(name), val);
        return val;
    }
    if (obj.kind != AMBA_INSTANCE) {
        amba_throw_text("field '%s' mung ana ing objek/instance", name);
    }
    AmbaClass *declaring = NULL;
    AmbaFieldMeta *meta = amba_find_field_meta(((AmbaInstance *)obj.as.ptr)->cls, name, &declaring);
    if (meta == NULL) {
        amba_throw_text("field '%s' ora ana", name);
    }
    amba_check_access(meta->access, declaring, caller, "field", name);
    if (!meta->mutable) {
        amba_throw_text("field '%s' iku saklek", name);
    }
    amba_instance_slot(obj, name, 1);
    AmbaValue *slot = amba_instance_slot(obj, name, 1);
    *slot = val;
    return val;
}

static AmbaValue *amba_field_cell(AmbaValue obj, const char *name, AmbaClass *caller) {
    if (obj.kind == AMBA_OBJEK) {
        AmbaMap *m = (AmbaMap *)obj.as.ptr;
        AmbaValue *slot = amba_map_get(m, name, strlen(name));
        if (slot == NULL) {
            amba_map_set(m, name, strlen(name), amba_null());
            slot = amba_map_get(m, name, strlen(name));
        }
        return slot;
    }
    if (obj.kind != AMBA_INSTANCE) {
        amba_throw_text("field '%s' mung ana ing objek/instance", name);
    }
    AmbaClass *declaring = NULL;
    AmbaFieldMeta *meta = amba_find_field_meta(((AmbaInstance *)obj.as.ptr)->cls, name, &declaring);
    if (meta == NULL) {
        amba_throw_text("field '%s' ora ana", name);
    }
    amba_check_access(meta->access, declaring, caller, "field", name);
    amba_instance_slot(obj, name, 1);
    return amba_instance_slot(obj, name, 1);
}

static AmbaValue amba_method_call_from(AmbaValue obj, AmbaClass *start, const char *name,
                                       int argc, AmbaValue *argv, AmbaClass *caller) {
    if (obj.kind != AMBA_INSTANCE) {
        amba_throw_text("metode '%s' mung kanggo instance", name);
    }
    AmbaClass *declaring = NULL;
    AmbaMethodMeta *meta = amba_find_method_meta(start, name, &declaring);
    if (meta == NULL) {
        amba_throw_text("metode '%s' ora ana", name);
    }
    amba_check_access(meta->access, declaring, caller, "metode", name);
    if (meta->arity != argc) {
        amba_throw_text("metode '%s' butuh %d argumen, diwenehi %d", name, meta->arity, argc);
    }
    return meta->fn(obj, argc, argv);
}

static AmbaValue amba_method_call(AmbaValue obj, const char *name, int argc,
                                  AmbaValue *argv, AmbaClass *caller) {
    if (obj.kind != AMBA_INSTANCE) {
        amba_throw_text("metode '%s' mung kanggo instance", name);
    }
    AmbaClass *cls = ((AmbaInstance *)obj.as.ptr)->cls;
    return amba_method_call_from(obj, cls, name, argc, argv, caller);
}

static AmbaValue amba_construct_from(AmbaValue inst, AmbaClass *start, int argc,
                                     AmbaValue *argv, AmbaClass *caller) {
    if (inst.kind != AMBA_INSTANCE) {
        amba_throw_text(" konstruksi butuh instance");
    }
    AmbaClass *declaring = NULL;
    AmbaMethodMeta *meta = amba_find_method_meta(start, "anyar", &declaring);
    if (meta == NULL) {
        if (argc != 0) {
            amba_throw_text("kelas ora duwe konstruktor kanggo %d argumen", argc);
        }
        return inst;
    }
    amba_check_access(meta->access, declaring, caller, "konstruktor", declaring->name);
    if (meta->arity != argc) {
        amba_throw_text("konstruktor '%s' butuh %d argumen, diwenehi %d",
                        declaring->name, meta->arity, argc);
    }
    meta->fn(inst, argc, argv);
    return inst;
}

static AmbaValue amba_construct(AmbaValue inst, int argc, AmbaValue *argv,
                                AmbaClass *caller) {
    if (inst.kind != AMBA_INSTANCE) {
        amba_throw_text("konstruksi butuh instance");
    }
    return amba_construct_from(inst, ((AmbaInstance *)inst.as.ptr)->cls, argc, argv, caller);
}

#endif /* AMBALANG_RUNTIME_C */
