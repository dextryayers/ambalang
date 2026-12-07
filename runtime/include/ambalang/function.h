#ifndef AMBALANG_FUNCTION_H
#define AMBALANG_FUNCTION_H

#include "ambalang/value.h"

/* Kode fungsi seragam: kabeh fungsi Ambalang duwe signature iki. */
typedef AmbaValue (*AmbaFnCode)(int argc, AmbaValue *argv);

struct AmbaFunction {
    AmbaFnCode code;
    AmbaValue *env; /* nilai sing dijupuk (capture by value) */
    int env_len;
};

#endif /* AMBALANG_FUNCTION_H */
