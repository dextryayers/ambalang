/* ------------------------------------------------------------
 * Promise / async
 * ------------------------------------------------------------ */

static AmbaValue amba_promise_resolved(AmbaValue v) {
    AmbaPromise *p = (AmbaPromise *)calloc(1, sizeof(AmbaPromise));
    if (!p) {
        amba_throw_text("memori entek");
    }
    pthread_mutex_init(&p->lock, NULL);
    p->has_thread = 0;
    p->joined = 1;
    p->failed = 0;
    p->value = v;
    return amba_janji(p);
}

typedef struct {
    AmbaPromise *promise;
    AmbaValue (*body)(int, AmbaValue *);
    int argc;
    AmbaValue *argv;
} AmbaTask;

static void *amba_async_thread(void *arg) {
    AmbaTask *task = (AmbaTask *)arg;
    AmbaPromise *p = task->promise;
    AmbaTryState state;
    if (setjmp(state.jb) == 0) {
        amba_try_push(&state);
        AmbaValue r = task->body(task->argc, task->argv);
        amba_try_pop();
        p->value = r;
        p->failed = 0;
    } else {
        amba_try_pop();
        p->value = amba_take_error();
        p->failed = 1;
    }
    free(task->argv);
    free(task);
    return NULL;
}

static AmbaValue amba_async_start(AmbaValue (*body)(int, AmbaValue *), int argc,
                                  AmbaValue *argv) {
    AmbaPromise *p = (AmbaPromise *)calloc(1, sizeof(AmbaPromise));
    if (!p) {
        amba_throw_text("memori entek");
    }
    pthread_mutex_init(&p->lock, NULL);
    p->has_thread = 1;
    p->joined = 0;
    p->failed = 0;
    AmbaTask *task = (AmbaTask *)calloc(1, sizeof(AmbaTask));
    if (!task) {
        amba_throw_text("memori entek");
    }
    task->promise = p;
    task->body = body;
    task->argc = argc;
    task->argv = (AmbaValue *)malloc(sizeof(AmbaValue) * (size_t)(argc > 0 ? argc : 1));
    if (!task->argv) {
        amba_throw_text("memori entek");
    }
    if (argc > 0) {
        memcpy(task->argv, argv, sizeof(AmbaValue) * (size_t)argc);
    }
    int rc = pthread_create(&p->thread, NULL, amba_async_thread, task);
    if (rc != 0) {
        free(task->argv);
        free(task);
        amba_throw_text("gagal nggawe thread async");
    }
    return amba_janji(p);
}

static AmbaValue amba_await(AmbaValue v) {
    if (v.kind != AMBA_JANJI) {
        return v;
    }
    AmbaPromise *p = (AmbaPromise *)v.as.ptr;
    if (p == NULL) {
        return amba_null();
    }
    if (p->has_thread) {
        pthread_mutex_lock(&p->lock);
        if (!p->joined) {
            pthread_join(p->thread, NULL);
            p->joined = 1;
        }
        pthread_mutex_unlock(&p->lock);
    }
    if (p->failed) {
        p->failed = 0;
        amba_throw(p->value);
    }
    return p->value;
}

