/* ------------------------------------------------------------
 * Builtin koleksi
 * ------------------------------------------------------------ */

static int amba_sort_cmp(const void *pa, const void *pb) {
    AmbaValue a = *(const AmbaValue *)pa;
    AmbaValue b = *(const AmbaValue *)pb;
    if (amba_is_num(a) && amba_is_num(b)) {
        double x = amba_number(a, "urut");
        double y = amba_number(b, "urut");
        return (x > y) - (x < y);
    }
    if (a.kind == AMBA_TEKS && b.kind == AMBA_TEKS) {
        AmbaString *x = (AmbaString *)a.as.ptr;
        AmbaString *y = (AmbaString *)b.as.ptr;
        size_t n = x->len < y->len ? x->len : y->len;
        int c = memcmp(x->data, y->data, n);
        if (c != 0) {
            return c;
        }
        return (x->len > y->len) - (x->len < y->len);
    }
    if (a.kind != b.kind) {
        return (int)a.kind - (int)b.kind;
    }
    return 0;
}

static AmbaValue amba_coll_urut(AmbaValue arr) {
    if (arr.kind != AMBA_LARIK) {
        amba_throw_text("urut butuh larik");
    }
    AmbaArray *a = (AmbaArray *)arr.as.ptr;
    qsort(a->data, a->len, sizeof(AmbaValue), amba_sort_cmp);
    return arr;
}

static AmbaValue amba_coll_balik(AmbaValue arr) {
    if (arr.kind != AMBA_LARIK) {
        amba_throw_text("balik butuh larik");
    }
    AmbaArray *a = (AmbaArray *)arr.as.ptr;
    for (size_t i = 0; i < a->len / 2; i++) {
        AmbaValue tmp = a->data[i];
        a->data[i] = a->data[a->len - 1 - i];
        a->data[a->len - 1 - i] = tmp;
    }
    return arr;
}

static AmbaValue amba_coll_indeks(AmbaValue arr, AmbaValue needle) {
    if (arr.kind != AMBA_LARIK) {
        amba_throw_text("indeks butuh larik");
    }
    AmbaArray *a = (AmbaArray *)arr.as.ptr;
    for (size_t i = 0; i < a->len; i++) {
        if (amba_equal(a->data[i], needle)) {
            return amba_int((long long)i);
        }
    }
    return amba_int(-1);
}

static AmbaMap *amba_coll_map(AmbaValue obj, const char *what) {
    if (obj.kind == AMBA_OBJEK) {
        return (AmbaMap *)obj.as.ptr;
    }
    if (obj.kind == AMBA_INSTANCE) {
        return &((AmbaInstance *)obj.as.ptr)->fields;
    }
    amba_throw_text("%s butuh objek", what);
}

static AmbaValue amba_coll_ana_kunci(AmbaValue obj, AmbaValue key) {
    AmbaMap *m = amba_coll_map(obj, "ana_kunci");
    AmbaString *k = amba_text_arg(key, "ana_kunci");
    return amba_logika(amba_map_get(m, k->data, k->len) != NULL);
}

static AmbaValue amba_coll_jupuk(AmbaValue obj, AmbaValue key) {
    AmbaMap *m = amba_coll_map(obj, "jupuk");
    AmbaString *k = amba_text_arg(key, "jupuk");
    AmbaValue *slot = amba_map_get(m, k->data, k->len);
    return slot != NULL ? *slot : amba_null();
}

static int amba_map_remove(AmbaMap *m, const char *key, size_t klen) {
    for (size_t i = 0; i < m->len; i++) {
        if (m->entries[i].klen == klen &&
            memcmp(m->entries[i].key, key, klen) == 0) {
            free(m->entries[i].key);
            memmove(&m->entries[i], &m->entries[i + 1],
                    (m->len - i - 1) * sizeof(AmbaMapEntry));
            m->len--;
            amba_map_rebuild(m);
            return 1;
        }
    }
    return 0;
}

static AmbaValue amba_coll_buang_kunci(AmbaValue obj, AmbaValue key) {
    AmbaMap *m = amba_coll_map(obj, "buang_kunci");
    AmbaString *k = amba_text_arg(key, "buang_kunci");
    return amba_logika(amba_map_remove(m, k->data, k->len));
}

/* ------------------------------------------------------------
 * Bantuan pencocokan pola
 * ------------------------------------------------------------ */

static int amba_pattern_array(AmbaValue v, long long n) {
    return v.kind == AMBA_LARIK &&
           (long long)((AmbaArray *)v.as.ptr)->len == n;
}

static int amba_pattern_has(AmbaValue v, const char *key, size_t klen) {
    if (v.kind == AMBA_OBJEK) {
        return amba_map_get((AmbaMap *)v.as.ptr, key, klen) != NULL;
    }
    if (v.kind == AMBA_INSTANCE) {
        return amba_map_get(&((AmbaInstance *)v.as.ptr)->fields, key, klen) != NULL;
    }
    return 0;
}

static AmbaValue amba_pattern_get(AmbaValue v, const char *key, size_t klen) {
    AmbaValue *slot = NULL;
    if (v.kind == AMBA_OBJEK) {
        slot = amba_map_get((AmbaMap *)v.as.ptr, key, klen);
    } else if (v.kind == AMBA_INSTANCE) {
        slot = amba_map_get(&((AmbaInstance *)v.as.ptr)->fields, key, klen);
    }
    return slot != NULL ? *slot : amba_null();
}
