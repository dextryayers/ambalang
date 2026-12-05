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

