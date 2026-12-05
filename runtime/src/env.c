/* ------------------------------------------------------------
 * Builtin lingkungan proses
 * ------------------------------------------------------------ */

static int amba_argc = 0;
static char **amba_argv = NULL;

static void amba_set_args(int argc, char **argv) {
    amba_argc = argc;
    amba_argv = argv;
}

static AmbaValue amba_env_argumen(void) {
    AmbaArray *out = amba_arr_new();
    for (int i = 1; i < amba_argc; i++) {
        amba_arr_push_raw(out, amba_text(amba_argv[i]));
    }
    return amba_larik(out);
}

static AmbaValue amba_env_jupuk(AmbaValue name) {
    AmbaString *n = amba_text_arg(name, "env");
    const char *v = getenv(n->data);
    return v != NULL ? amba_text(v) : amba_null();
}

static AmbaValue amba_env_set(AmbaValue name, AmbaValue value) {
    AmbaString *n = amba_text_arg(name, "set_env");
    AmbaString *v = amba_text_arg(value, "set_env");
    return amba_logika(setenv(n->data, v->data, 1) == 0);
}

static AmbaValue amba_env_direktori_kerja(void) {
    size_t cap = 256;
    for (;;) {
        char *buf = (char *)malloc(cap);
        if (!buf) {
            amba_throw_text("memori entek");
        }
        if (getcwd(buf, cap) != NULL) {
            AmbaValue out = amba_text(buf);
            free(buf);
            return out;
        }
        free(buf);
        if (errno != ERANGE) {
            amba_throw_text("ora bisa njupuk direktori kerja");
        }
        cap *= 2;
    }
}

static AmbaValue amba_env_ganti_direktori(AmbaValue path) {
    AmbaString *p = amba_text_arg(path, "ganti_direktori");
    return amba_logika(chdir(p->data) == 0);
}
