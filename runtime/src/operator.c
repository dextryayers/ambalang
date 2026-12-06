/* ------------------------------------------------------------
 * Operator
 * ------------------------------------------------------------ */

static int amba_is_num(AmbaValue v) {
    return v.kind == AMBA_ANGKA || v.kind == AMBA_DESIMAL;
}

static double amba_number(AmbaValue v, const char *op) {
    if (v.kind == AMBA_ANGKA) return (double)v.as.i;
    if (v.kind == AMBA_DESIMAL) return v.as.d;
    amba_throw_text("operasi %s butuh angka", op);
}

static long long amba_integer(AmbaValue v, const char *op) {
    if (v.kind == AMBA_ANGKA) return v.as.i;
    if (v.kind == AMBA_LOGIKA) return v.as.b ? 1 : 0;
    amba_throw_text("operasi %s butuh angka bulat", op);
}

static AmbaValue amba_op_add(AmbaValue a, AmbaValue b) {
    if (a.kind == AMBA_TEKS || b.kind == AMBA_TEKS) {
        AmbaValue ta = amba_to_text(a);
        AmbaValue tb = amba_to_text(b);
        AmbaString *sa = (AmbaString *)ta.as.ptr;
        AmbaString *sb = (AmbaString *)tb.as.ptr;
        AmbaString *out = (AmbaString *)malloc(sizeof(AmbaString));
        if (!out) {
            amba_throw_text("memori entek");
        }
        size_t len;
        size_t ukuran;
        if (!amba_size_add(sa->len, sb->len, &len) ||
            !amba_size_add(len, 1, &ukuran)) {
            amba_throw_text("ukuran teks ngluwihi wates");
        }
        char *data = (char *)malloc(ukuran);
        if (!data) {
            amba_throw_text("memori entek");
        }
        memcpy(data, sa->data, sa->len);
        memcpy(data + sa->len, sb->data, sb->len);
        data[len] = '\0';
        out->len = len;
        out->data = data;
        return amba_teks(out);
    }
    if (a.kind == AMBA_LARIK && b.kind == AMBA_LARIK) {
        AmbaArray *x = (AmbaArray *)a.as.ptr;
        AmbaArray *y = (AmbaArray *)b.as.ptr;
        AmbaArray *out = amba_arr_new();
        for (size_t i = 0; i < x->len; i++) amba_arr_push_raw(out, x->data[i]);
        for (size_t i = 0; i < y->len; i++) amba_arr_push_raw(out, y->data[i]);
        return amba_larik(out);
    }
    if (!amba_is_num(a) || !amba_is_num(b)) {
        amba_throw_text("operasi + butuh angka, teks, utawa larik");
    }
    if (a.kind == AMBA_ANGKA && b.kind == AMBA_ANGKA) {
        return amba_int((long long)((unsigned long long)a.as.i + (unsigned long long)b.as.i));
    }
    return amba_des(amba_number(a, "+") + amba_number(b, "+"));
}

static AmbaValue amba_op_sub(AmbaValue a, AmbaValue b) {
    if (!amba_is_num(a) || !amba_is_num(b)) {
        amba_throw_text("operasi - butuh angka");
    }
    if (a.kind == AMBA_ANGKA && b.kind == AMBA_ANGKA) {
        return amba_int((long long)((unsigned long long)a.as.i - (unsigned long long)b.as.i));
    }
    return amba_des(amba_number(a, "-") - amba_number(b, "-"));
}

static AmbaValue amba_op_mul(AmbaValue a, AmbaValue b) {
    if (!amba_is_num(a) || !amba_is_num(b)) {
        amba_throw_text("operasi * butuh angka");
    }
    if (a.kind == AMBA_ANGKA && b.kind == AMBA_ANGKA) {
        return amba_int((long long)((unsigned long long)a.as.i * (unsigned long long)b.as.i));
    }
    return amba_des(amba_number(a, "*") * amba_number(b, "*"));
}

static AmbaValue amba_op_div(AmbaValue a, AmbaValue b) {
    if (!amba_is_num(a) || !amba_is_num(b)) {
        amba_throw_text("operasi / butuh angka");
    }
    if (a.kind == AMBA_ANGKA && b.kind == AMBA_ANGKA) {
        if (b.as.i == 0) {
            amba_throw_text("pembagian karo nol");
        }
        if (a.as.i == INT64_MIN && b.as.i == -1) {
            return amba_int(INT64_MIN);
        }
        return amba_int(a.as.i / b.as.i);
    }
    double d = amba_number(b, "/");
    if (d == 0.0) {
        amba_throw_text("pembagian karo nol");
    }
    return amba_des(amba_number(a, "/") / d);
}

static AmbaValue amba_op_mod(AmbaValue a, AmbaValue b) {
    if (!amba_is_num(a) || !amba_is_num(b)) {
        amba_throw_text("operasi %% butuh angka");
    }
    if (a.kind == AMBA_ANGKA && b.kind == AMBA_ANGKA) {
        if (b.as.i == 0) {
            amba_throw_text("modulo karo nol");
        }
        return amba_int(a.as.i % b.as.i);
    }
    double d = amba_number(b, "%");
    if (d == 0.0) {
        amba_throw_text("modulo karo nol");
    }
    return amba_des(fmod(amba_number(a, "%"), d));
}

static AmbaValue amba_op_pow(AmbaValue a, AmbaValue b) {
    if (!amba_is_num(a) || !amba_is_num(b)) {
        amba_throw_text("operasi ** butuh angka");
    }
    if (a.kind == AMBA_ANGKA && b.kind == AMBA_ANGKA && b.as.i >= 0) {
        uint64_t base = (uint64_t)a.as.i;
        uint64_t exp = (uint64_t)b.as.i;
        uint64_t out = 1;
        while (exp > 0) {
            if (exp & 1) out *= base;
            base *= base;
            exp >>= 1;
        }
        return amba_int((long long)out);
    }
    return amba_des(pow(amba_number(a, "**"), amba_number(b, "**")));
}

static AmbaValue amba_op_neg(AmbaValue a) {
    if (a.kind == AMBA_ANGKA) {
        return amba_int((long long)(0ULL - (unsigned long long)a.as.i));
    }
    if (a.kind == AMBA_DESIMAL) {
        return amba_des(-a.as.d);
    }
    amba_throw_text("operasi - butuh angka");
}

static AmbaValue amba_op_not(AmbaValue a) {
    return amba_logika(!amba_truthy(a));
}

static AmbaValue amba_op_bitnot(AmbaValue a) {
    return amba_int(~amba_integer(a, "~"));
}

static int amba_equal_depth(AmbaValue a, AmbaValue b, int depth) {
    int handled = 0;
    int py_eq = amba_py_equal(a, b, &handled);
    if (handled) {
        return py_eq;
    }
    if (amba_is_num(a) && amba_is_num(b)) {
        if (a.kind == AMBA_ANGKA && b.kind == AMBA_ANGKA) return a.as.i == b.as.i;
        return amba_number(a, "==") == amba_number(b, "==");
    }
    if (a.kind != b.kind) {
        return 0;
    }
    switch (a.kind) {
    case AMBA_KOSONG:
        return 1;
    case AMBA_LOGIKA:
        return a.as.b == b.as.b;
    case AMBA_TEKS: {
        AmbaString *x = (AmbaString *)a.as.ptr;
        AmbaString *y = (AmbaString *)b.as.ptr;
        return x->len == y->len && memcmp(x->data, y->data, x->len) == 0;
    }
    case AMBA_LARIK: {
        if (a.as.ptr == b.as.ptr) return 1;
        if (depth >= 32) return 0;
        AmbaArray *x = (AmbaArray *)a.as.ptr;
        AmbaArray *y = (AmbaArray *)b.as.ptr;
        if (x->len != y->len) return 0;
        for (size_t i = 0; i < x->len; i++) {
            if (!amba_equal_depth(x->data[i], y->data[i], depth + 1)) return 0;
        }
        return 1;
    }
    case AMBA_OBJEK: {
        if (a.as.ptr == b.as.ptr) return 1;
        if (depth >= 32) return 0;
        AmbaMap *x = (AmbaMap *)a.as.ptr;
        AmbaMap *y = (AmbaMap *)b.as.ptr;
        if (x->len != y->len) return 0;
        for (size_t i = 0; i < x->len; i++) {
            AmbaValue *slot = amba_map_get(y, x->entries[i].key, x->entries[i].klen);
            if (slot == NULL) return 0;
            if (!amba_equal_depth(x->entries[i].value, *slot, depth + 1)) return 0;
        }
        return 1;
    }
    default:
        return a.as.ptr == b.as.ptr;
    }
}

static int amba_equal(AmbaValue a, AmbaValue b) {
    return amba_equal_depth(a, b, 0);
}

static int amba_compare(AmbaValue a, AmbaValue b, const char *op) {
    if (amba_is_num(a) && amba_is_num(b)) {
        double x = amba_number(a, op);
        double y = amba_number(b, op);
        if (strcmp(op, "<") == 0) return x < y;
        if (strcmp(op, "<=") == 0) return x <= y;
        if (strcmp(op, ">") == 0) return x > y;
        return x >= y;
    }
    if (a.kind == AMBA_TEKS && b.kind == AMBA_TEKS) {
        AmbaString *x = (AmbaString *)a.as.ptr;
        AmbaString *y = (AmbaString *)b.as.ptr;
        size_t n = x->len < y->len ? x->len : y->len;
        int c = memcmp(x->data, y->data, n);
        if (c == 0) {
            if (x->len < y->len) c = -1;
            else if (x->len > y->len) c = 1;
        }
        if (strcmp(op, "<") == 0) return c < 0;
        if (strcmp(op, "<=") == 0) return c <= 0;
        if (strcmp(op, ">") == 0) return c > 0;
        return c >= 0;
    }
    amba_throw_text("operasi %s butuh angka utawa teks", op);
}

static AmbaValue amba_op_eq(AmbaValue a, AmbaValue b) {
    return amba_logika(amba_equal(a, b));
}

static AmbaValue amba_op_ne(AmbaValue a, AmbaValue b) {
    return amba_logika(!amba_equal(a, b));
}

static AmbaValue amba_contains(AmbaValue container, AmbaValue needle) {
    if (container.kind == AMBA_LARIK) {
        AmbaArray *a = (AmbaArray *)container.as.ptr;
        for (size_t i = 0; i < a->len; i++) {
            if (amba_equal(a->data[i], needle)) {
                return amba_logika(1);
            }
        }
        return amba_logika(0);
    }
    if (container.kind == AMBA_OBJEK) {
        if (needle.kind != AMBA_TEKS) {
            return amba_logika(0);
        }
        AmbaString *s = (AmbaString *)needle.as.ptr;
        return amba_logika(
            amba_map_get((AmbaMap *)container.as.ptr, s->data, s->len) != NULL);
    }
    if (container.kind == AMBA_TEKS) {
        if (needle.kind != AMBA_TEKS) {
            amba_throw_text("operasi 'ing' ing teks butuh teks");
        }
        AmbaString *hay = (AmbaString *)container.as.ptr;
        AmbaString *part = (AmbaString *)needle.as.ptr;
        if (part->len == 0) {
            return amba_logika(1);
        }
        return amba_logika(
            amba_memmem(hay->data, hay->len, part->data, part->len) != NULL);
    }
    amba_throw_text("operasi 'ing' butuh larik, teks, utawa objek");
}

static AmbaValue amba_op_lt(AmbaValue a, AmbaValue b) {
    return amba_logika(amba_compare(a, b, "<"));
}

static AmbaValue amba_op_le(AmbaValue a, AmbaValue b) {
    return amba_logika(amba_compare(a, b, "<="));
}

static AmbaValue amba_op_gt(AmbaValue a, AmbaValue b) {
    return amba_logika(amba_compare(a, b, ">"));
}

static AmbaValue amba_op_ge(AmbaValue a, AmbaValue b) {
    return amba_logika(amba_compare(a, b, ">="));
}

static AmbaValue amba_op_band(AmbaValue a, AmbaValue b) {
    return amba_int(amba_integer(a, "&") & amba_integer(b, "&"));
}

static AmbaValue amba_op_bor(AmbaValue a, AmbaValue b) {
    return amba_int(amba_integer(a, "|") | amba_integer(b, "|"));
}

static AmbaValue amba_op_bxor(AmbaValue a, AmbaValue b) {
    return amba_int(amba_integer(a, "^") ^ amba_integer(b, "^"));
}

static AmbaValue amba_op_shl(AmbaValue a, AmbaValue b) {
    long long sh = amba_integer(b, "<<");
    if (sh < 0 || sh > 63) {
        amba_throw_text("shift metu saka wates");
    }
    return amba_int((long long)((unsigned long long)amba_integer(a, "<<") << sh));
}

static AmbaValue amba_op_shr(AmbaValue a, AmbaValue b) {
    long long sh = amba_integer(b, ">>");
    if (sh < 0 || sh > 63) {
        amba_throw_text("shift metu saka wates");
    }
    return amba_int((long long)((unsigned long long)amba_integer(a, ">>") >> sh));
}

