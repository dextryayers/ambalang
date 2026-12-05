#ifndef AMBALANG_ASYNC_H
#define AMBALANG_ASYNC_H

#include <pthread.h>

#include "ambalang/value.h"

struct AmbaPromise {
    pthread_t thread;
    int has_thread;
    pthread_mutex_t lock;
    int joined;
    int failed;
    AmbaValue value;
};

#endif /* AMBALANG_ASYNC_H */
