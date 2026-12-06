/* ------------------------------------------------------------
 * Builtin waktu lan acak
 * ------------------------------------------------------------ */

static uint64_t amba_rng_state = 0;

static uint64_t amba_rng_next(void) {
    if (amba_rng_state == 0) {
        struct timespec ts;
        clock_gettime(CLOCK_REALTIME, &ts);
        amba_rng_state = (uint64_t)ts.tv_sec ^ ((uint64_t)ts.tv_nsec << 21) ^
                         ((uint64_t)getpid() << 42);
        if (amba_rng_state == 0) {
            amba_rng_state = 0x9e3779b97f4a7c15ULL;
        }
    }
    uint64_t x = amba_rng_state;
    x ^= x >> 12;
    x ^= x << 25;
    x ^= x >> 27;
    amba_rng_state = x;
    return x * 0x2545F4914F6CDD1DULL;
}

static AmbaValue amba_sys_wektu(void) {
    return amba_int((long long)time(NULL));
}

static AmbaValue amba_sys_wektu_mili(void) {
    struct timespec ts;
    clock_gettime(CLOCK_REALTIME, &ts);
    return amba_int((long long)ts.tv_sec * 1000 + ts.tv_nsec / 1000000);
}

static AmbaValue amba_sys_acak(void) {
    return amba_des((double)(amba_rng_next() >> 11) * (1.0 / 9007199254740992.0));
}

static AmbaValue amba_sys_jalankan(AmbaValue cmd) {
    AmbaString *s = amba_text_arg(cmd, "jalankan");
    fflush(NULL);
    int status = system(s->data);
    if (status < 0) {
        amba_throw_text("ora bisa nglakokake printah: %s", s->data);
    }
#ifdef _WIN32
    return amba_int(status);
#else
    if (WIFEXITED(status)) {
        return amba_int(WEXITSTATUS(status));
    }
    return amba_int(128 + (WIFSIGNALED(status) ? WTERMSIG(status) : 0));
#endif
}

static AmbaValue amba_sys_jalankan_output(AmbaValue cmd) {
    AmbaString *s = amba_text_arg(cmd, "jalankan_output");
    fflush(NULL);
#ifdef _WIN32
    FILE *pipe = _popen(s->data, "r");
#else
    FILE *pipe = popen(s->data, "r");
#endif
    if (pipe == NULL) {
        amba_throw_text("ora bisa nglakokake printah: %s", s->data);
    }
    AmbaBuf buf = {0};
    char chunk[4096];
    size_t n;
    while ((n = fread(chunk, 1, sizeof(chunk), pipe)) > 0) {
        amba_buf_put(&buf, chunk, n);
    }
#ifdef _WIN32
    int status = _pclose(pipe);
#else
    int status = pclose(pipe);
#endif
    if (status < 0) {
        amba_throw_text("printah gagal: %s", s->data);
    }
    AmbaValue out = amba_buf_to_text(buf.data != NULL ? buf.data : "", buf.len);
    free(buf.data);
    return out;
}

static AmbaValue amba_sys_acak_rentang(AmbaValue min, AmbaValue max) {
    long long lo = amba_integer(min, "acak_rentang");
    long long hi = amba_integer(max, "acak_rentang");
    if (hi <= lo) {
        return amba_int(lo);
    }
    unsigned long long span = (unsigned long long)hi - (unsigned long long)lo;
    return amba_int((long long)((unsigned long long)lo + amba_rng_next() % span));
}
