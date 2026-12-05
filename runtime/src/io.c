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

