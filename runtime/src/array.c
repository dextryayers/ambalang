/* ------------------------------------------------------------
 * Larik dan objek
 * ------------------------------------------------------------ */

static AmbaArray *amba_arr_new(void) {
    AmbaArray *a = (AmbaArray *)malloc(sizeof(AmbaArray));
    if (!a) {
        amba_throw_text("memori entek");
    }
    a->len = 0;
    a->cap = 0;
    a->data = NULL;
    return a;
}

static void amba_arr_reserve(AmbaArray *a, size_t need) {
    if (need <= a->cap) {
        return;
    }
    size_t cap = a->cap == 0 ? 8 : a->cap;
    while (cap < need) {
        if (cap > SIZE_MAX / 2) {
            cap = need;
            break;
        }
        cap *= 2;
    }
    size_t bytes;
    if (!amba_size_mul(cap, sizeof(AmbaValue), &bytes)) {
        amba_throw_text("ukuran larik ngluwihi wates");
    }
    AmbaValue *p = (AmbaValue *)realloc(a->data, bytes);
    if (!p) {
        amba_throw_text("memori entek");
    }
    a->data = p;
    a->cap = cap;
}

static void amba_arr_push_raw(AmbaArray *a, AmbaValue v) {
    amba_arr_reserve(a, a->len + 1);
    a->data[a->len++] = v;
}

static AmbaMap *amba_map_new(void) {
    AmbaMap *m = (AmbaMap *)malloc(sizeof(AmbaMap));
    if (!m) {
        amba_throw_text("memori entek");
    }
    m->len = 0;
    m->cap = 0;
    m->entries = NULL;
    m->index = NULL;
    m->index_cap = 0;
    return m;
}

static uint64_t amba_map_hash(const char *key, size_t klen) {
    /* FNV-1a */
    uint64_t h = 1469598103934665603ULL;
    for (size_t i = 0; i < klen; i++) {
        h ^= (unsigned char)key[i];
        h *= 1099511628211ULL;
    }
    return h;
}

static void amba_map_index_put(AmbaMap *m, size_t entry) {
    size_t mask = m->index_cap - 1;
    size_t slot =
        (size_t)amba_map_hash(m->entries[entry].key, m->entries[entry].klen) & mask;
    while (m->index[slot] != 0) {
        slot = (slot + 1) & mask;
    }
    m->index[slot] = entry + 1;
}

static void amba_map_reindex(AmbaMap *m, size_t index_cap) {
    size_t bytes;
    if (!amba_size_mul(index_cap, sizeof(size_t), &bytes)) {
        amba_throw_text("ukuran indeks objek ngluwihi wates");
    }
    size_t *index = (size_t *)calloc(index_cap, sizeof(size_t));
    if (!index) {
        amba_throw_text("memori entek");
    }
    free(m->index);
    m->index = index;
    m->index_cap = index_cap;
    for (size_t i = 0; i < m->len; i++) {
        amba_map_index_put(m, i);
    }
}

static void amba_map_ensure_index(AmbaMap *m) {
    if (m->index_cap != 0 && m->len < m->index_cap / 2) {
        return;
    }
    size_t cap = m->index_cap == 0 ? 16 : m->index_cap;
    while (m->len >= cap / 2) {
        if (cap > SIZE_MAX / 2) {
            amba_throw_text("ukuran indeks objek ngluwihi wates");
        }
        cap *= 2;
    }
    amba_map_reindex(m, cap);
}

/* Dipanggil sawise entri dibusak langsung saka entries. */
static void amba_map_rebuild(AmbaMap *m) {
    if (m->index_cap != 0) {
        amba_map_reindex(m, m->index_cap);
    }
}

static AmbaValue *amba_map_get(AmbaMap *m, const char *key, size_t klen) {
    if (m == NULL) {
        return NULL;
    }
    if (m->index_cap == 0) {
        for (size_t i = 0; i < m->len; i++) {
            if (m->entries[i].klen == klen &&
                memcmp(m->entries[i].key, key, klen) == 0) {
                return &m->entries[i].value;
            }
        }
        return NULL;
    }
    size_t mask = m->index_cap - 1;
    size_t slot = (size_t)amba_map_hash(key, klen) & mask;
    while (m->index[slot] != 0) {
        size_t entry = m->index[slot] - 1;
        if (m->entries[entry].klen == klen &&
            memcmp(m->entries[entry].key, key, klen) == 0) {
            return &m->entries[entry].value;
        }
        slot = (slot + 1) & mask;
    }
    return NULL;
}

static void amba_map_set(AmbaMap *m, const char *key, size_t klen, AmbaValue v) {
    AmbaValue *slot = amba_map_get(m, key, klen);
    if (slot != NULL) {
        *slot = v;
        return;
    }
    if (m->len == m->cap) {
        size_t cap = 8;
        size_t bytes;
        if (m->cap != 0 && !amba_size_mul(m->cap, 2, &cap)) {
            amba_throw_text("ukuran objek ngluwihi wates");
        }
        if (!amba_size_mul(cap, sizeof(AmbaMapEntry), &bytes)) {
            amba_throw_text("ukuran objek ngluwihi wates");
        }
        AmbaMapEntry *p = (AmbaMapEntry *)realloc(m->entries, bytes);
        if (!p) {
            amba_throw_text("memori entek");
        }
        m->entries = p;
        m->cap = cap;
    }
    size_t kbytes;
    if (!amba_size_add(klen, 1, &kbytes)) {
        amba_throw_text("dawa kunci ngluwihi wates");
    }
    char *copy = (char *)malloc(kbytes);
    if (!copy) {
        amba_throw_text("memori entek");
    }
    memcpy(copy, key, klen);
    copy[klen] = '\0';
    amba_map_ensure_index(m);
    m->entries[m->len].key = copy;
    m->entries[m->len].klen = klen;
    m->entries[m->len].value = v;
    amba_map_index_put(m, m->len);
    m->len++;
}

static int64_t amba_as_index(AmbaValue v, const char *what) {
    if (v.kind != AMBA_ANGKA) {
        amba_throw_text("%s kudu angka", what);
    }
    return (int64_t)v.as.i;
}

static AmbaValue *amba_arr_slot(AmbaArray *a, int64_t idx, int for_write) {
    if (idx < 0) {
        idx += (int64_t)a->len;
    }
    if (idx < 0) {
        amba_throw_text("indeks larik metu saka wates");
    }
    if (for_write) {
        if ((size_t)idx >= a->len) {
            size_t old = a->len;
            amba_arr_reserve(a, (size_t)idx + 1);
            for (size_t i = old; i <= (size_t)idx; i++) {
                a->data[i] = amba_null();
            }
            a->len = (size_t)idx + 1;
        }
    } else if ((size_t)idx >= a->len) {
        amba_throw_text("indeks larik metu saka wates");
    }
    return &a->data[idx];
}

static AmbaValue amba_index_get(AmbaValue obj, AmbaValue idx) {
    if (obj.kind == AMBA_PY) {
        return amba_py_index_get(obj, idx);
    }
    if (obj.kind == AMBA_LARIK) {
        AmbaArray *a = (AmbaArray *)obj.as.ptr;
        return *amba_arr_slot(a, amba_as_index(idx, "indeks larik"), 0);
    }
    if (obj.kind == AMBA_TEKS) {
        AmbaString *s = (AmbaString *)obj.as.ptr;
        int64_t i = amba_as_index(idx, "indeks teks");
        if (i < 0) {
            i += (int64_t)s->len;
        }
        if (i < 0 || (size_t)i >= s->len) {
            amba_throw_text("indeks teks metu saka wates");
        }
        return amba_buf_to_text(s->data + i, 1);
    }
    if (obj.kind == AMBA_OBJEK) {
        if (idx.kind != AMBA_TEKS) {
            amba_throw_text("kunci objek kudu teks");
        }
        AmbaString *k = (AmbaString *)idx.as.ptr;
        AmbaValue *slot = amba_map_get((AmbaMap *)obj.as.ptr, k->data, k->len);
        return slot != NULL ? *slot : amba_null();
    }
    amba_throw_text("nilai ora bisa diindeks");
}

static AmbaValue amba_index_set(AmbaValue obj, AmbaValue idx, AmbaValue val) {
    if (obj.kind == AMBA_PY) {
        return amba_py_index_set(obj, idx, val);
    }
    if (obj.kind == AMBA_LARIK) {
        AmbaArray *a = (AmbaArray *)obj.as.ptr;
        *amba_arr_slot(a, amba_as_index(idx, "indeks larik"), 1) = val;
        return val;
    }
    if (obj.kind == AMBA_OBJEK) {
        if (idx.kind != AMBA_TEKS) {
            amba_throw_text("kunci objek kudu teks");
        }
        AmbaString *k = (AmbaString *)idx.as.ptr;
        amba_map_set((AmbaMap *)obj.as.ptr, k->data, k->len, val);
        return val;
    }
    amba_throw_text("nilai ora bisa diindeks");
}

static AmbaValue *amba_index_cell(AmbaValue obj, AmbaValue idx) {
    if (obj.kind == AMBA_LARIK) {
        AmbaArray *a = (AmbaArray *)obj.as.ptr;
        return amba_arr_slot(a, amba_as_index(idx, "indeks larik"), 1);
    }
    if (obj.kind == AMBA_OBJEK) {
        if (idx.kind != AMBA_TEKS) {
            amba_throw_text("kunci objek kudu teks");
        }
        AmbaString *k = (AmbaString *)idx.as.ptr;
        AmbaValue *slot = amba_map_get((AmbaMap *)obj.as.ptr, k->data, k->len);
        if (slot == NULL) {
            amba_map_set((AmbaMap *)obj.as.ptr, k->data, k->len, amba_null());
            slot = amba_map_get((AmbaMap *)obj.as.ptr, k->data, k->len);
        }
        return slot;
    }
    amba_throw_text("nilai ora bisa dijupuk alamate");
}

static AmbaValue amba_new_array(void) {
    return amba_larik(amba_arr_new());
}

static AmbaValue amba_new_object(void) {
    return amba_objek(amba_map_new());
}

static AmbaValue amba_object_set(AmbaValue obj, const char *key, size_t klen,
                                 AmbaValue val) {
    if (obj.kind != AMBA_OBJEK) {
        amba_throw_text("object_set butuh objek");
    }
    amba_map_set((AmbaMap *)obj.as.ptr, key, klen, val);
    return val;
}

static AmbaValue amba_len(AmbaValue v) {
    if (v.kind == AMBA_PY) {
        return amba_int(amba_py_len(v));
    }
    if (v.kind == AMBA_TEKS) {
        return amba_int((long long)((AmbaString *)v.as.ptr)->len);
    }
    if (v.kind == AMBA_LARIK) {
        return amba_int((long long)((AmbaArray *)v.as.ptr)->len);
    }
    if (v.kind == AMBA_OBJEK) {
        return amba_int((long long)((AmbaMap *)v.as.ptr)->len);
    }
    if (v.kind == AMBA_INSTANCE) {
        return amba_int((long long)((AmbaInstance *)v.as.ptr)->fields.len);
    }
    amba_throw_text("dawa() butuh teks, larik, utawa objek");
}

static AmbaValue amba_push(AmbaValue arr, AmbaValue val) {
    if (arr.kind != AMBA_LARIK) {
        amba_throw_text("dorong() butuh larik");
    }
    amba_arr_push_raw((AmbaArray *)arr.as.ptr, val);
    return arr;
}

static AmbaValue amba_pop(AmbaValue arr) {
    if (arr.kind != AMBA_LARIK) {
        amba_throw_text("buang() butuh larik");
    }
    AmbaArray *a = (AmbaArray *)arr.as.ptr;
    if (a->len == 0) {
        return amba_null();
    }
    return a->data[--a->len];
}

static AmbaValue amba_keys(AmbaValue obj) {
    AmbaArray *out = amba_arr_new();
    if (obj.kind == AMBA_OBJEK) {
        AmbaMap *m = (AmbaMap *)obj.as.ptr;
        for (size_t i = 0; i < m->len; i++) {
            amba_arr_push_raw(out, amba_buf_to_text(m->entries[i].key, m->entries[i].klen));
        }
    } else if (obj.kind == AMBA_INSTANCE) {
        AmbaInstance *in = (AmbaInstance *)obj.as.ptr;
        for (size_t i = 0; i < in->fields.len; i++) {
            amba_arr_push_raw(out, amba_buf_to_text(in->fields.entries[i].key,
                                                   in->fields.entries[i].klen));
        }
    } else {
        amba_throw_text("kunci() butuh objek");
    }
    return amba_larik(out);
}

static long long amba_iter_len(AmbaValue v) {
    if (v.kind == AMBA_PY) {
        return amba_py_iter_len(v);
    }
    if (v.kind == AMBA_LARIK) {
        return (long long)((AmbaArray *)v.as.ptr)->len;
    }
    if (v.kind == AMBA_TEKS) {
        return (long long)((AmbaString *)v.as.ptr)->len;
    }
    if (v.kind == AMBA_OBJEK) {
        return (long long)((AmbaMap *)v.as.ptr)->len;
    }
    amba_throw_text("kanggo ... ing butuh larik, teks, utawa objek");
}

static AmbaValue amba_iter_key(AmbaValue v, long long i) {
    if (v.kind == AMBA_PY) {
        return amba_int(i);
    }
    if (v.kind == AMBA_LARIK || v.kind == AMBA_TEKS) {
        return amba_int(i);
    }
    if (v.kind == AMBA_OBJEK) {
        AmbaMap *m = (AmbaMap *)v.as.ptr;
        if (i < 0 || (size_t)i >= m->len) {
            amba_throw_text("indeks iterasi metu saka wates");
        }
        return amba_buf_to_text(m->entries[i].key, m->entries[i].klen);
    }
    amba_throw_text("iterasi kunci ora didhukung");
}

static AmbaValue amba_iter_value(AmbaValue v, long long i) {
    if (v.kind == AMBA_PY) {
        return amba_py_iter_value(v, i);
    }
    if (v.kind == AMBA_LARIK) {
        AmbaArray *a = (AmbaArray *)v.as.ptr;
        if (i < 0 || (size_t)i >= a->len) {
            amba_throw_text("indeks iterasi metu saka wates");
        }
        return a->data[i];
    }
    if (v.kind == AMBA_TEKS) {
        AmbaString *s = (AmbaString *)v.as.ptr;
        if (i < 0 || (size_t)i >= s->len) {
            amba_throw_text("indeks iterasi metu saka wates");
        }
        return amba_buf_to_text(s->data + i, 1);
    }
    if (v.kind == AMBA_OBJEK) {
        return amba_iter_key(v, i);
    }
    amba_throw_text("iterasi nilai ora didhukung");
}

static AmbaValue amba_iter_pair(AmbaValue v, long long i) {
    if (v.kind == AMBA_PY) {
        return amba_py_iter_value(v, i);
    }
    if (v.kind == AMBA_OBJEK) {
        AmbaMap *m = (AmbaMap *)v.as.ptr;
        if (i < 0 || (size_t)i >= m->len) {
            amba_throw_text("indeks iterasi metu saka wates");
        }
        return m->entries[i].value;
    }
    return amba_iter_value(v, i);
}

static AmbaValue amba_range(AmbaValue start, AmbaValue end, int inclusive) {
    if (start.kind != AMBA_ANGKA || end.kind != AMBA_ANGKA) {
        amba_throw_text("range .. butuh angka");
    }
    long long a = start.as.i;
    long long b = end.as.i + (inclusive ? 1 : 0);
    AmbaArray *out = amba_arr_new();
    for (long long i = a; i < b; i++) {
        amba_arr_push_raw(out, amba_int(i));
    }
    return amba_larik(out);
}

static int64_t amba_slice_bound(AmbaValue v, int64_t len, int64_t dflt) {
    int64_t n = v.kind == AMBA_KOSONG ? dflt : amba_as_index(v, "wates slice");
    if (n < 0) {
        n += len;
    }
    if (n < 0) {
        n = 0;
    }
    if (n > len) {
        n = len;
    }
    return n;
}

static AmbaValue amba_slice(AmbaValue obj, AmbaValue start, AmbaValue end, int inclusive) {
    if (obj.kind == AMBA_LARIK) {
        AmbaArray *a = (AmbaArray *)obj.as.ptr;
        int64_t len = (int64_t)a->len;
        int64_t from = amba_slice_bound(start, len, 0);
        int64_t to = amba_slice_bound(end, len, len);
        if (inclusive && to < len) {
            to++;
        }
        if (to < from) {
            to = from;
        }
        AmbaArray *out = amba_arr_new();
        for (int64_t i = from; i < to; i++) {
            amba_arr_push_raw(out, a->data[i]);
        }
        return amba_larik(out);
    }
    if (obj.kind == AMBA_TEKS) {
        AmbaString *s = (AmbaString *)obj.as.ptr;
        int64_t len = (int64_t)s->len;
        int64_t from = amba_slice_bound(start, len, 0);
        int64_t to = amba_slice_bound(end, len, len);
        if (inclusive && to < len) {
            to++;
        }
        if (to < from) {
            to = from;
        }
        return amba_buf_to_text(s->data + from, (size_t)(to - from));
    }
    amba_throw_text("slice butuh larik utawa teks");
}

