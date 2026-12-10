/* ------------------------------------------------------------
 * Debugger sumber Ambalang
 *
 * Kode iki mung aktif nalika generated C dikompilasi kanthi
 * -DAMBALANG_DEBUG. Hook statement dikirim dening codegen. Protokol
 * komunikasi karo adapter DAP yaiku baris teks ing stderr (event) lan
 * stdin (perintah).
 * ------------------------------------------------------------ */

#ifdef AMBALANG_DEBUG

typedef struct {
    const char *name;
    const char *type;
    AmbaValue *value;
} AmbaDebugVar;

static int amba_dbg_loaded = 0;
static int amba_dbg_step = 0;
static char amba_dbg_breakpoints[8192];
static const char *amba_dbg_last_file = NULL;
static int amba_dbg_last_line = 0;

static void amba_dbg_load(void) {
    if (amba_dbg_loaded) {
        return;
    }
    amba_dbg_loaded = 1;
    const char *env = getenv("AMBALANG_DEBUG_BREAKPOINTS");
    if (env && *env) {
        size_t len = strlen(env);
        if (len >= sizeof(amba_dbg_breakpoints)) {
            len = sizeof(amba_dbg_breakpoints) - 1;
        }
        memcpy(amba_dbg_breakpoints, env, len);
        amba_dbg_breakpoints[len] = '\0';
    }
    const char *entry = getenv("AMBALANG_DEBUG_STOP_ON_ENTRY");
    if (entry && *entry && strcmp(entry, "0") != 0) {
        amba_dbg_step = 1;
    }
}

static int amba_dbg_path_eq(const char *a, const char *b, size_t len) {
    if (strlen(b) != len) {
        return 0;
    }
#ifdef _WIN32
    return _strnicmp(a, b, len) == 0;
#else
    return strncmp(a, b, len) == 0;
#endif
}

static int amba_dbg_breakpoint(const char *file, int line) {
    amba_dbg_load();
    const char *cursor = amba_dbg_breakpoints;
    while (*cursor) {
        const char *comma = strchr(cursor, ',');
        size_t len = comma ? (size_t)(comma - cursor) : strlen(cursor);
        const char *bar = memchr(cursor, '|', len);
        if (bar) {
            size_t path_len = (size_t)(bar - cursor);
            int bp_line = atoi(bar + 1);
            if (bp_line == line && amba_dbg_path_eq(cursor, file, path_len)) {
                return 1;
            }
        } else {
            int bp_line = atoi(cursor);
            if (bp_line == line) {
                return 1;
            }
        }
        if (!comma) {
            break;
        }
        cursor = comma + 1;
    }
    return 0;
}

static void amba_dbg_emit(const char *format, ...) {
    va_list args;
    fputs("@@AMBALANG_DEBUG@@ ", stderr);
    va_start(args, format);
    vfprintf(stderr, format, args);
    va_end(args);
    fputc('\n', stderr);
    fflush(stderr);
}

static void amba_dbg_print_value(AmbaValue value) {
    amba_print_value(stderr, value);
}

static void amba_dbg_vars(AmbaDebugVar *vars, int count) {
    for (int i = 0; i < count; i++) {
        fprintf(
            stderr,
            "@@AMBALANG_DEBUG@@ var|%s|%s|",
            vars[i].name ? vars[i].name : "",
            vars[i].type ? vars[i].type : ""
        );
        if (vars[i].value) {
            amba_dbg_print_value(*vars[i].value);
        } else {
            fputs("kosong", stderr);
        }
        fputc('\n', stderr);
    }
    fputs("@@AMBALANG_DEBUG@@ vars-end|\n", stderr);
    fflush(stderr);
}

static void amba_dbg_eval(AmbaDebugVar *vars, int count, const char *name) {
    for (int i = 0; i < count; i++) {
        if (vars[i].name && strcmp(vars[i].name, name) == 0) {
            fprintf(stderr, "@@AMBALANG_DEBUG@@ value|%s|%s|", vars[i].name, vars[i].type ? vars[i].type : "");
            if (vars[i].value) {
                amba_dbg_print_value(*vars[i].value);
            } else {
                fputs("kosong", stderr);
            }
            fputc('\n', stderr);
            fflush(stderr);
            return;
        }
    }
    amba_dbg_emit("error|variabel '%s' ora ditemokake", name);
}

static void amba_debug_stmt(
    const char *file,
    int line,
    const char *function,
    AmbaDebugVar *vars,
    int count
) {
    int breakpoint = amba_dbg_breakpoint(file, line);
    if (
        breakpoint
        && amba_dbg_last_file
        && amba_dbg_last_line == line
        && strcmp(amba_dbg_last_file, file) == 0
    ) {
        breakpoint = 0;
    }
    if (breakpoint || amba_dbg_step) {
        amba_dbg_step = 0;
        amba_dbg_last_file = file;
        amba_dbg_last_line = line;
        amba_dbg_emit(
            "stopped|%s|%d|%s|%s",
            file,
            line,
            function ? function : "?",
            breakpoint ? "breakpoint" : "step"
        );

        char command[512];
        while (fgets(command, sizeof(command), stdin)) {
            command[strcspn(command, "\r\n")] = '\0';
            char *argument = strchr(command, ' ');
            if (argument) {
                *argument = '\0';
                argument++;
                while (*argument == ' ') {
                    argument++;
                }
            }
            if (strcmp(command, "continue") == 0 || strcmp(command, "c") == 0) {
                amba_dbg_last_file = file;
                amba_dbg_last_line = line;
                return;
            }
            if (
                strcmp(command, "step") == 0
                || strcmp(command, "s") == 0
                || strcmp(command, "next") == 0
                || strcmp(command, "n") == 0
            ) {
                amba_dbg_step = 1;
                amba_dbg_last_file = file;
                amba_dbg_last_line = line;
                return;
            }
            if (strcmp(command, "vars") == 0 || strcmp(command, "v") == 0) {
                amba_dbg_vars(vars, count);
                continue;
            }
            if (strcmp(command, "eval") == 0 && argument) {
                amba_dbg_eval(vars, count, argument);
                continue;
            }
            if (strcmp(command, "breakpoints") == 0 && argument) {
                size_t len = strlen(argument);
                if (len >= sizeof(amba_dbg_breakpoints)) {
                    len = sizeof(amba_dbg_breakpoints) - 1;
                }
                memcpy(amba_dbg_breakpoints, argument, len);
                amba_dbg_breakpoints[len] = '\0';
                continue;
            }
            if (strcmp(command, "quit") == 0 || strcmp(command, "q") == 0) {
                exit(0);
            }
            amba_dbg_emit("error|printah ora dingerteni");
        }
    }
    amba_dbg_last_file = file;
    amba_dbg_last_line = line;
}

#endif /* AMBALANG_DEBUG */
