/* ------------------------------------------------------------
 * Teks dan format
 * ------------------------------------------------------------ */

static AmbaString *amba_str_new(const char *data, size_t len) {
    AmbaString *s = (AmbaString *)malloc(sizeof(AmbaString));
    if (!s) {
        fputs("Kesalahan fatal: memori entek\n", stderr);
        exit(1);
    }
    size_t ukuran;
    if (!amba_size_add(len, 1, &ukuran)) {
        fputs("Kesalahan fatal: ukuran teks ngluwihi wates\n", stderr);
        exit(1);
    }
    char *copy = (char *)malloc(ukuran);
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
    size_t need;
    if (!amba_size_add(b->len, extra, &need) || !amba_size_add(need, 1, &need)) {
        fputs("Kesalahan fatal: ukuran teks ngluwihi wates\n", stderr);
        exit(1);
    }
    if (need <= b->cap) {
        return;
    }
    size_t cap = b->cap == 0 ? 64 : b->cap;
    while (cap < need) {
        if (cap > SIZE_MAX / 2) {
            cap = need;
            break;
        }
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
    case AMBA_FUNGSI:
        amba_buf_puts(&b, "<fungsi>");
        break;
    case AMBA_PENUNJUK:
        amba_buf_printf(&b, "<penunjuk %p>", v.as.ptr);
        break;
    case AMBA_PY: {
        AmbaValue text = amba_py_text_value(v);
        AmbaString *s = (AmbaString *)text.as.ptr;
        if (s != NULL) {
            amba_buf_put(&b, s->data, s->len);
        }
        break;
    }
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
    if (v.kind == AMBA_PY) {
        return amba_py_text_value(v);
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
    case AMBA_FUNGSI:
        return 1;
    case AMBA_PENUNJUK: {
        AmbaPointer *p = (AmbaPointer *)v.as.ptr;
        return p != NULL && (p->cell != NULL || p->raw != NULL);
    }
    case AMBA_PY:
        return amba_py_truthy_value(v);
    default:
        return 0;
    }
}

