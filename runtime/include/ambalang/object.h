#ifndef AMBALANG_OBJECT_H
#define AMBALANG_OBJECT_H

#include "ambalang/array.h"

enum {
    AMBA_UMUM = 0,
    AMBA_PRIBADI = 1,
    AMBA_TERLINDUNGI = 2
};

typedef struct {
    const char *name;
    int access;
    int mutable;
} AmbaFieldMeta;

typedef struct {
    const char *name;
    int min_arity;
    int max_arity; /* -1 berarti variadic */
    int access;
    AmbaMethodFn fn;
} AmbaMethodMeta;

struct AmbaClass {
    const char *name;
    AmbaClass *parent;
    size_t field_count;
    const AmbaFieldMeta *fields;
    size_t method_count;
    const AmbaMethodMeta *methods;
};

struct AmbaInstance {
    AmbaClass *cls;
    AmbaMap fields;
};

#endif /* AMBALANG_OBJECT_H */
