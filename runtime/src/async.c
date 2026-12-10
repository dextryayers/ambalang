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
        pthread_mutex_destroy(&p->lock);
        free(p);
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
    pthread_mutex_lock(&p->lock);
    if (p->has_thread && !p->joined) {
        pthread_join(p->thread, NULL);
        p->joined = 1;
    }
    AmbaValue value = p->value;
    int failed = p->failed;
    pthread_mutex_unlock(&p->lock);
    if (failed) {
        amba_throw(value);
    }
    return value;
}


/* ------------------------------------------------------------
 * Cabang paralel: saben statement ing blok cangkeman dadi thread
 * dhewe, banjur kabeh digabung. Kesalahan pisanan dibalekake sawise
 * kabeh thread rampung supaya ora ana thread sing ditinggal.
 * ------------------------------------------------------------ */

typedef struct {
    pthread_t thread;
    AmbaValue fn;
    AmbaValue result;
    int started;
    int failed;
} AmbaParallel;

static _Thread_local int amba_parallel_pending = 0;
static _Thread_local AmbaValue amba_parallel_error;

static void *amba_parallel_thread(void *arg) {
    AmbaParallel *task = (AmbaParallel *)arg;
    AmbaTryState state;
    if (setjmp(state.jb) == 0) {
        amba_try_push(&state);
        task->result = amba_panggil_fungsi(task->fn, 0, NULL);
        amba_try_pop();
    } else {
        amba_try_pop();
        task->result = amba_take_error();
        task->failed = 1;
    }
    return NULL;
}

static void amba_parallel_start(AmbaParallel *task, AmbaValue fn) {
    task->fn = fn;
    task->result = amba_null();
    task->failed = 0;
    task->started = 0;
    if (pthread_create(&task->thread, NULL, amba_parallel_thread, task) != 0) {
        const char *message = "gagal nggawe thread paralel";
        task->result = amba_buf_to_text(message, strlen(message));
        task->failed = 1;
    } else {
        task->started = 1;
    }
}

static void amba_parallel_join(AmbaParallel *task) {
    if (task->started) {
        pthread_join(task->thread, NULL);
        task->started = 0;
    }
    if (task->failed && !amba_parallel_pending) {
        amba_parallel_error = task->result;
        amba_parallel_pending = 1;
    }
}

static AmbaValue amba_parallel_result(AmbaParallel *task) {
    return task->result;
}

static void amba_parallel_finish(void) {
    if (amba_parallel_pending) {
        AmbaValue error = amba_parallel_error;
        amba_parallel_pending = 0;
        amba_throw(error);
    }
}
