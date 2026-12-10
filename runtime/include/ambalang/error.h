#ifndef AMBALANG_ERROR_H
#define AMBALANG_ERROR_H

#include <setjmp.h>

typedef struct AmbaFrame AmbaFrame;

typedef struct AmbaTryState {
    jmp_buf jb;
    struct AmbaTryState *prev;
    AmbaFrame *frame_top;
} AmbaTryState;

#endif /* AMBALANG_ERROR_H */
