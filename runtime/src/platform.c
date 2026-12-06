/* ------------------------------------------------------------
 * Shim portabilitas OS/CRT
 *
 * Windows (MinGW/MSVC) ora nyedhiyakake sawetara fungsi POSIX, lan macOS
 * beda path library. Kabeh cabang platform dikumpulake ing modul iki.
 * ------------------------------------------------------------ */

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
    return _putenv_s(name, value);
#else
    return setenv(name, value, 1);
#endif
}

int amba_change_dir(const char *path) {
#ifdef _WIN32
    return _chdir(path);
#else
    return chdir(path);
#endif
}

char *amba_working_dir(void) {
#ifdef _WIN32
    return _getcwd(NULL, 0);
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
    return _access(path, 0) == 0;
#else
    return access(path, F_OK) == 0;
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
