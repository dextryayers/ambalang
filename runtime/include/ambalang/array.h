#ifndef AMBALANG_ARRAY_H
#define AMBALANG_ARRAY_H

#include "ambalang/value.h"

struct AmbaArray {
    size_t len;
    size_t cap;
    AmbaValue *data;
};

typedef struct {
    char *key;
    size_t klen;
    AmbaValue value;
} AmbaMapEntry;

struct AmbaMap {
    size_t len;
    size_t cap;
    AmbaMapEntry *entries;
    /* Indeks hash kanggo lookup cepet; urutan entries tetep urutan sisip. */
    size_t *index;
    size_t index_cap;
};

#endif /* AMBALANG_ARRAY_H */
