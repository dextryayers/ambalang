#ifndef AMBALANG_ERROR_H
#define AMBALANG_ERROR_H

#include <setjmp.h>

typedef struct AmbaTryState {
    jmp_buf jb;
    struct AmbaTryState *prev;
} AmbaTryState;

#endif /* AMBALANG_ERROR_H */
