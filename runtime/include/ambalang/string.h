#ifndef AMBALANG_STRING_H
#define AMBALANG_STRING_H

#include "ambalang/value.h"

struct AmbaString {
    size_t len;
    const char *data;
};

#endif /* AMBALANG_STRING_H */
