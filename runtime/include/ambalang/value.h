#ifndef AMBALANG_VALUE_H
#define AMBALANG_VALUE_H

#include <stddef.h>

typedef enum {
    AMBA_KOSONG = 0,
    AMBA_ANGKA,
    AMBA_DESIMAL,
    AMBA_LOGIKA,
    AMBA_TEKS,
    AMBA_LARIK,
    AMBA_OBJEK,
    AMBA_INSTANCE,
    AMBA_JANJI,
    AMBA_PENUNJUK,
    AMBA_FUNGSI,
    AMBA_PY
} AmbaKind;

typedef struct AmbaValue AmbaValue;
typedef struct AmbaString AmbaString;
typedef struct AmbaArray AmbaArray;
typedef struct AmbaMap AmbaMap;
typedef struct AmbaPromise AmbaPromise;
typedef struct AmbaFunction AmbaFunction;
typedef struct AmbaPointer AmbaPointer;
typedef struct AmbaClass AmbaClass;
typedef struct AmbaInstance AmbaInstance;
typedef AmbaValue (*AmbaMethodFn)(AmbaValue self, int argc, AmbaValue *argv);

struct AmbaValue {
    AmbaKind kind;
    union {
        long long i;
        double d;
        int b;
        void *ptr;
    } as;
};

#endif /* AMBALANG_VALUE_H */
