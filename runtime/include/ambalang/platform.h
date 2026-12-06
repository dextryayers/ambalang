#ifndef AMBALANG_PLATFORM_H
#define AMBALANG_PLATFORM_H

/*
 * Shim portabilitas: kabeh beda OS/CRT (Windows, macOS, Linux) dikumpulake
 * ing kene supaya modul runtime liyane tetep nggunakake API sing padha.
 */

#include <stddef.h>
#include <stdio.h>

#if defined(_WIN32)
#ifndef WIN32_LEAN_AND_MEAN
#define WIN32_LEAN_AND_MEAN
#endif
#ifndef NOMINMAX
#define NOMINMAX
#endif
#include <direct.h>
#include <io.h>
#include <process.h>
#include <windows.h>
#else
#include <unistd.h>
#endif

/* Aritmetika ukuran sing aman saka overflow; bali 1 yen sukses. */
int amba_size_add(size_t a, size_t b, size_t *out);
int amba_size_mul(size_t a, size_t b, size_t *out);

/* ID proses saiki. */
long amba_process_id(void);

/* Wektu tembok Unix: detik lan nanodetik. */
void amba_wall_time(long long *sec, long *nsec);

/* Wektu tembok Unix ing milidetik. */
long long amba_wall_millis(void);

/* Turu kanthi milidetik; nilai negatif dianggep nol. */
void amba_sleep_ms(long long ms);

/* Buka berkas kanthi path UTF-8. */
FILE *amba_fopen(const char *path, const char *mode);

/* Busak berkas; bali 0 yen sukses. */
int amba_remove(const char *path);

/* Setel variabel lingkungan; bali 0 yen sukses. */
int amba_set_env(const char *name, const char *value);

/* Ganti direktori kerja; bali 0 yen sukses. */
int amba_change_dir(const char *path);

/* Direktori kerja saiki minangka teks alokasi malloc, utawa NULL. */
char *amba_working_dir(void);

/* 1 yen path ana (berkas utawa direktori). */
int amba_file_exists(const char *path);

/* Nglakokake printah shell; bali status mentah kaya system(). */
int amba_system(const char *command);

/* Pipe printah shell; padha karo popen()/pclose(). */
FILE *amba_popen(const char *command, const char *mode);
int amba_pclose(FILE *stream);

/*
 * Maca siji baris saka stream menyang buffer sing tuwuh.
 * Buffer *line kudu diinisialisasi NULL/0. Bali dawa baris, utawa -1 ing EOF
 * utawa gagal.
 */
long long amba_read_line(char **line, size_t *cap, FILE *stream);

/* memmem portabel: golek needle ing hay, utawa NULL. */
const void *amba_memmem(const void *hay, size_t hay_len,
                        const void *needle, size_t needle_len);

#endif /* AMBALANG_PLATFORM_H */
