/* ------------------------------------------------------------
 * Pointer dan memori mentah
 * ------------------------------------------------------------ */

static AmbaValue amba_pointer_cell(AmbaValue *cell, int mutable) {
    AmbaPointer *p = (AmbaPointer *)malloc(sizeof(AmbaPointer));
    if (!p) {
        amba_throw_text("memori entek");
    }
    p->cell = cell;
    p->raw = NULL;
    p->owned = 0;
    p->mutable = mutable != 0;
    return amba_penunjuk(p);
}

static AmbaValue amba_alokasi(AmbaValue n) {
    long long size = amba_integer(n, "alokasi");
    if (size < 0) {
        amba_throw_text("ukuran alokasi ora kena negatif");
    }
    if (size == 0) size = 1;
    if ((unsigned long long)size > (unsigned long long)SIZE_MAX) {
        amba_throw_text("ukuran alokasi ngluwihi wates platform");
    }
    void *raw = calloc((size_t)size, 1);
    if (!raw) {
        amba_throw_text("alokasi gagal: memori entek");
    }
    AmbaPointer *p = (AmbaPointer *)malloc(sizeof(AmbaPointer));
    if (!p) {
        free(raw);
        amba_throw_text("memori entek");
    }
    p->cell = NULL;
    p->raw = raw;
    p->owned = 1;
    p->mutable = 1;
    return amba_penunjuk(p);
}

static AmbaValue amba_deref(AmbaValue ptr) {
    if (ptr.kind != AMBA_PENUNJUK) {
        amba_throw_text("referensi() butuh penunjuk");
    }
    AmbaPointer *p = (AmbaPointer *)ptr.as.ptr;
    if (p == NULL || p->cell == NULL) {
        amba_throw_text("penunjuk iki ora nunjuk menyang variabel");
    }
    return *p->cell;
}

static AmbaValue amba_write_ptr(AmbaValue ptr, AmbaValue val) {
    if (ptr.kind != AMBA_PENUNJUK) {
        amba_throw_text("tulis() butuh penunjuk");
    }
    AmbaPointer *p = (AmbaPointer *)ptr.as.ptr;
    if (p == NULL || p->cell == NULL) {
        amba_throw_text("penunjuk iki ora nunjuk menyang variabel");
    }
    if (!p->mutable) {
        amba_throw_text("pinjaman iki ora kena ditulisi");
    }
    *p->cell = val;
    return val;
}

static AmbaValue amba_free_ptr(AmbaValue ptr) {
    if (ptr.kind != AMBA_PENUNJUK) {
        amba_throw_text("bebas() butuh penunjuk");
    }
    AmbaPointer *p = (AmbaPointer *)ptr.as.ptr;
    if (p != NULL && p->owned && p->raw != NULL) {
        free(p->raw);
        p->raw = NULL;
        p->owned = 0;
    }
    return amba_null();
}

