/* ------------------------------------------------------------
 * Kesalahan dan try/catch
 * ------------------------------------------------------------ */

static _Thread_local AmbaTryState *amba_try_top = NULL;
static _Thread_local AmbaValue amba_pending_error;
static _Thread_local int amba_pending_set = 0;

struct AmbaFrame {
    const char *function;
    const char *file;
    int line;
    AmbaFrame *prev;
};

static _Thread_local AmbaFrame *amba_frame_top = NULL;

static void amba_frame_enter(AmbaFrame *frame, const char *function, const char *file, int line) {
    frame->function = function;
    frame->file = file;
    frame->line = line;
    frame->prev = amba_frame_top;
    amba_frame_top = frame;
}

static void amba_frame_leave(AmbaFrame *frame) {
    if (frame == NULL) {
        return;
    }
    if (amba_frame_top == frame) {
        amba_frame_top = frame->prev;
        return;
    }
    AmbaFrame *cursor = amba_frame_top;
    while (cursor != NULL && cursor->prev != frame) {
        cursor = cursor->prev;
    }
    if (cursor != NULL) {
        cursor->prev = frame->prev;
    }
}

static AmbaValue amba_buf_to_text(const char *data, size_t len);
static void amba_fmt_value(char **out, size_t *out_len, AmbaValue v, int depth);
static void amba_print_value(FILE *f, AmbaValue v);

static void amba_try_push(AmbaTryState *st) {
    st->prev = amba_try_top;
    st->frame_top = amba_frame_top;
    amba_try_top = st;
}

static void amba_try_pop(void) {
    if (amba_try_top != NULL) {
        amba_frame_top = amba_try_top->frame_top;
        amba_try_top = amba_try_top->prev;
    }
}

static AmbaValue amba_take_error(void) {
    amba_pending_set = 0;
    return amba_pending_error;
}

static void amba_report_uncaught(void) {
    if (amba_frame_top != NULL) {
        fputs("Jejak tumpukan:", stderr);
        for (AmbaFrame *frame = amba_frame_top; frame != NULL; frame = frame->prev) {
            fprintf(stderr, "\n  ing %s (%s:%d)", frame->function, frame->file, frame->line);
        }
        fputc('\n', stderr);
    }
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

static AmbaValue amba_force_unwrap(AmbaValue v) {
    if (v.kind == AMBA_KOSONG) {
        amba_throw_text("celeng() nemokake nilai kosong");
    }
    return v;
}

static AmbaValue amba_force_unwrap_or(AmbaValue v, AmbaValue fallback) {
    return v.kind == AMBA_KOSONG ? fallback : v;
}

static _Noreturn void amba_fatal(AmbaValue v) {
    fputs("Kesalahan fatal: ", stderr);
    amba_print_value(stderr, v);
    fputc('\n', stderr);
    fflush(stderr);
    exit(1);
}

static void amba_check_arity_range(const char *name, int got, int min, int max) {
    if (got >= min && (max < 0 || got <= max)) {
        return;
    }
    if (max < 0) {
        amba_throw_text("fungsi '%s' butuh paling sethithik %d argumen, diwenehi %d",
                        name, min, got);
    } else if (min == max) {
        amba_throw_text("fungsi '%s' butuh %d argumen, diwenehi %d", name, min, got);
    } else {
        amba_throw_text("fungsi '%s' butuh %d nganti %d argumen, diwenehi %d",
                        name, min, max, got);
    }
}

static void amba_check_arity(const char *name, int got, int want) {
    amba_check_arity_range(name, got, want, want);
}

