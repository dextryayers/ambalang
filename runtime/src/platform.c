/* ------------------------------------------------------------
 * Shim portabilitas OS/CRT
 *
 * Windows (MinGW/MSVC) ora nyedhiyakake sawetara fungsi POSIX, lan macOS
 * beda path library. Kabeh cabang platform dikumpulake ing modul iki.
 * ------------------------------------------------------------ */

#ifdef _WIN32
/* CRT Windows nggunakake code page ANSI; path lan printah kita UTF-8. */
static wchar_t *amba_wide_from_utf8(const char *s) {
    int n = MultiByteToWideChar(CP_UTF8, 0, s, -1, NULL, 0);
    if (n <= 0) {
        return NULL;
    }
    wchar_t *w = (wchar_t *)malloc((size_t)n * sizeof(wchar_t));
    if (w == NULL) {
        return NULL;
    }
    if (MultiByteToWideChar(CP_UTF8, 0, s, -1, w, n) <= 0) {
        free(w);
        return NULL;
    }
    return w;
}

static char *amba_utf8_from_wide(const wchar_t *w) {
    int n = WideCharToMultiByte(CP_UTF8, 0, w, -1, NULL, 0, NULL, NULL);
    if (n <= 0) {
        return NULL;
    }
    char *s = (char *)malloc((size_t)n);
    if (s == NULL) {
        return NULL;
    }
    if (WideCharToMultiByte(CP_UTF8, 0, w, -1, s, n, NULL, NULL) <= 0) {
        free(s);
        return NULL;
    }
    return s;
}
#endif

FILE *amba_fopen(const char *path, const char *mode) {
#ifdef _WIN32
    wchar_t *wpath = amba_wide_from_utf8(path);
    wchar_t *wmode = amba_wide_from_utf8(mode);
    FILE *f = (wpath != NULL && wmode != NULL) ? _wfopen(wpath, wmode) : NULL;
    free(wpath);
    free(wmode);
    return f;
#else
    return fopen(path, mode);
#endif
}

int amba_remove(const char *path) {
#ifdef _WIN32
    wchar_t *wpath = amba_wide_from_utf8(path);
    int rc = (wpath != NULL) ? _wremove(wpath) : -1;
    free(wpath);
    return rc;
#else
    return remove(path);
#endif
}

int amba_size_add(size_t a, size_t b, size_t *out) {
    if (a > SIZE_MAX - b) {
        return 0;
    }
    *out = a + b;
    return 1;
}

int amba_size_mul(size_t a, size_t b, size_t *out) {
    if (a != 0 && b > SIZE_MAX / a) {
        return 0;
    }
    *out = a * b;
    return 1;
}

long amba_process_id(void) {
#ifdef _WIN32
    return (long)_getpid();
#else
    return (long)getpid();
#endif
}

void amba_wall_time(long long *sec, long *nsec) {
#ifdef _WIN32
    FILETIME ft;
    ULARGE_INTEGER ticks;
    GetSystemTimeAsFileTime(&ft);
    ticks.LowPart = ft.dwLowDateTime;
    ticks.HighPart = ft.dwHighDateTime;
    /* 100-nanodetik wiwit 1601; offset menyang epoch Unix 1970. */
    ticks.QuadPart -= 116444736000000000ULL;
    if (sec != NULL) {
        *sec = (long long)(ticks.QuadPart / 10000000ULL);
    }
    if (nsec != NULL) {
        *nsec = (long)((ticks.QuadPart % 10000000ULL) * 100ULL);
    }
#else
    struct timespec ts;
    clock_gettime(CLOCK_REALTIME, &ts);
    if (sec != NULL) {
        *sec = (long long)ts.tv_sec;
    }
    if (nsec != NULL) {
        *nsec = (long)ts.tv_nsec;
    }
#endif
}

long long amba_wall_millis(void) {
    long long sec = 0;
    long nsec = 0;
    amba_wall_time(&sec, &nsec);
    return sec * 1000LL + (long long)(nsec / 1000000L);
}

void amba_sleep_ms(long long ms) {
    if (ms <= 0) {
        return;
    }
#ifdef _WIN32
    Sleep((DWORD)(ms > 0x7fffffffLL ? 0x7fffffffLL : ms));
#else
    struct timespec ts;
    ts.tv_sec = (time_t)(ms / 1000);
    ts.tv_nsec = (long)((ms % 1000) * 1000000LL);
    while (nanosleep(&ts, &ts) != 0 && errno == EINTR) {
    }
#endif
}

int amba_set_env(const char *name, const char *value) {
#ifdef _WIN32
    wchar_t *wname = amba_wide_from_utf8(name);
    wchar_t *wvalue = amba_wide_from_utf8(value);
    int rc = (wname != NULL && wvalue != NULL) ? _wputenv_s(wname, wvalue) : -1;
    free(wname);
    free(wvalue);
    return rc;
#else
    return setenv(name, value, 1);
#endif
}

int amba_change_dir(const char *path) {
#ifdef _WIN32
    wchar_t *wpath = amba_wide_from_utf8(path);
    int rc = (wpath != NULL) ? _wchdir(wpath) : -1;
    free(wpath);
    return rc;
#else
    return chdir(path);
#endif
}

char *amba_working_dir(void) {
#ifdef _WIN32
    wchar_t *wide = _wgetcwd(NULL, 0);
    if (wide == NULL) {
        return NULL;
    }
    char *utf8 = amba_utf8_from_wide(wide);
    free(wide);
    return utf8;
#else
    size_t cap = 256;
    for (;;) {
        char *buf = (char *)malloc(cap);
        if (buf == NULL) {
            return NULL;
        }
        if (getcwd(buf, cap) != NULL) {
            return buf;
        }
        free(buf);
        if (errno != ERANGE) {
            return NULL;
        }
        cap *= 2;
    }
#endif
}

int amba_file_exists(const char *path) {
#ifdef _WIN32
    wchar_t *wpath = amba_wide_from_utf8(path);
    int exists = (wpath != NULL) && _waccess(wpath, 0) == 0;
    free(wpath);
    return exists;
#else
    return access(path, F_OK) == 0;
#endif
}

int amba_system(const char *command) {
#ifdef _WIN32
    wchar_t *wcmd = amba_wide_from_utf8(command);
    int rc = (wcmd != NULL) ? _wsystem(wcmd) : -1;
    free(wcmd);
    return rc;
#else
    return system(command);
#endif
}

FILE *amba_popen(const char *command, const char *mode) {
#ifdef _WIN32
    wchar_t *wcmd = amba_wide_from_utf8(command);
    wchar_t *wmode = amba_wide_from_utf8(mode);
    FILE *pipe = (wcmd != NULL && wmode != NULL) ? _wpopen(wcmd, wmode) : NULL;
    free(wcmd);
    free(wmode);
    return pipe;
#else
    return popen(command, mode);
#endif
}

int amba_pclose(FILE *stream) {
#ifdef _WIN32
    return _pclose(stream);
#else
    return pclose(stream);
#endif
}

long long amba_read_line(char **line, size_t *cap, FILE *stream) {
    if (*line == NULL || *cap == 0) {
        size_t initial = 128;
        char *buf = (char *)malloc(initial);
        if (buf == NULL) {
            return -1;
        }
        *line = buf;
        *cap = initial;
    }
    size_t len = 0;
    int c = EOF;
    while ((c = fgetc(stream)) != EOF) {
        if (len + 1 >= *cap) {
            size_t next = *cap * 2;
            char *buf = (char *)realloc(*line, next);
            if (buf == NULL) {
                return -1;
            }
            *line = buf;
            *cap = next;
        }
        (*line)[len++] = (char)c;
        if (c == '\n') {
            break;
        }
    }
    if (len == 0 && c == EOF) {
        return -1;
    }
    (*line)[len] = '\0';
    return (long long)len;
}

const void *amba_memmem(const void *hay, size_t hay_len,
                        const void *needle, size_t needle_len) {
    const unsigned char *h = (const unsigned char *)hay;
    const unsigned char *n = (const unsigned char *)needle;
    if (needle_len == 0) {
        return h;
    }
    if (hay_len < needle_len) {
        return NULL;
    }
    for (size_t i = 0; i <= hay_len - needle_len; i++) {
        if (h[i] == n[0] && memcmp(h + i, n, needle_len) == 0) {
            return h + i;
        }
    }
    return NULL;
}
