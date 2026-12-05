#ifndef AMBALANG_MEMORY_H
#define AMBALANG_MEMORY_H

#include "ambalang/value.h"

struct AmbaPointer {
    AmbaValue *cell;
    void *raw;
    int owned;
    int mutable;
};

#endif /* AMBALANG_MEMORY_H */
