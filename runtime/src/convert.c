/* ------------------------------------------------------------
 * Konversi dan pemeriksaan tipe
 * ------------------------------------------------------------ */

static const char *amba_kind_name(AmbaValue v) {
    switch (v.kind) {
    case AMBA_KOSONG: return "kosong";
    case AMBA_ANGKA: return "angka";
    case AMBA_DESIMAL: return "desimal";
    case AMBA_LOGIKA: return "logika";
    case AMBA_TEKS: return "teks";
    case AMBA_LARIK: return "larik";
    case AMBA_OBJEK: return "objek";
    case AMBA_INSTANCE: {
        AmbaInstance *in = (AmbaInstance *)v.as.ptr;
        return in != NULL && in->cls != NULL ? in->cls->name : "instance";
    }
    case AMBA_JANJI: return "janji";
    case AMBA_FUNGSI: return "fungsi";
    case AMBA_PENUNJUK: return "penunjuk";
    default: return "?";
    }
}

static AmbaValue amba_type_of(AmbaValue v) {
    return amba_text(amba_kind_name(v));
}

static int amba_is_subclass(AmbaClass *c, AmbaClass *base) {
    for (; c != NULL; c = c->parent) {
        if (c == base) {
            return 1;
        }
    }
    return 0;
}

static int amba_value_has_type(AmbaValue v, const char *type, AmbaClass *cls) {
    if (cls != NULL) {
        return v.kind == AMBA_INSTANCE &&
               amba_is_subclass(((AmbaInstance *)v.as.ptr)->cls, cls);
    }
    if (strcmp(type, "kosong") == 0) return v.kind == AMBA_KOSONG;
    if (strcmp(type, "angka") == 0) return v.kind == AMBA_ANGKA;
    if (strcmp(type, "desimal") == 0) return v.kind == AMBA_DESIMAL;
    if (strcmp(type, "logika") == 0) return v.kind == AMBA_LOGIKA;
    if (strcmp(type, "teks") == 0) return v.kind == AMBA_TEKS;
    if (strcmp(type, "larik") == 0) return v.kind == AMBA_LARIK;
    if (strcmp(type, "objek") == 0) return v.kind == AMBA_OBJEK;
    if (strcmp(type, "janji") == 0) return v.kind == AMBA_JANJI;
    if (strcmp(type, "penunjuk") == 0) return v.kind == AMBA_PENUNJUK;
    if (strcmp(type, "pinjaman") == 0) return v.kind == AMBA_PENUNJUK;
    return 0;
}

static void amba_check_type(AmbaValue v, const char *type, AmbaClass *cls, const char *what) {
    if (!amba_value_has_type(v, type, cls)) {
        amba_throw_text("%s kudu %s, dudu %s", what, type, amba_kind_name(v));
    }
}

static AmbaValue amba_default_value(const char *type) {
    if (strcmp(type, "angka") == 0) return amba_int(0);
    if (strcmp(type, "desimal") == 0) return amba_des(0.0);
    if (strcmp(type, "logika") == 0) return amba_logika(0);
    if (strcmp(type, "teks") == 0) return amba_teks(amba_str_cstr(""));
    if (strcmp(type, "larik") == 0) return amba_larik(amba_arr_new());
    if (strcmp(type, "objek") == 0) return amba_objek(amba_map_new());
    return amba_null();
}

static long long amba_text_to_int(AmbaString *s, const char *what) {
    errno = 0;
    char *end = NULL;
    long long n = strtoll(s->data, &end, 10);
    while (end != NULL && *end != '\0' && isspace((unsigned char)*end)) {
        end++;
    }
    if (errno != 0 || end == s->data || end == NULL || *end != '\0') {
        amba_throw_text("%s ora bisa dikonversi dadi angka", what);
    }
    return n;
}

static double amba_text_to_double(AmbaString *s, const char *what) {
    errno = 0;
    char *end = NULL;
    double n = strtod(s->data, &end);
    while (end != NULL && *end != '\0' && isspace((unsigned char)*end)) {
        end++;
    }
    if (errno != 0 || end == s->data || end == NULL || *end != '\0') {
        amba_throw_text("%s ora bisa dikonversi dadi desimal", what);
    }
    return n;
}

static AmbaValue amba_cast(AmbaValue v, const char *type, AmbaClass *cls, int checked) {
    if (cls != NULL) {
        if (amba_value_has_type(v, type, cls)) {
            return v;
        }
        amba_throw_text("nilai dudu turunan %s", type);
    }
    if (checked) {
        amba_check_type(v, type, NULL, "nilai");
        return v;
    }
    if (strcmp(type, "angka") == 0) {
        switch (v.kind) {
        case AMBA_ANGKA: return v;
        case AMBA_DESIMAL: return amba_int((long long)v.as.d);
        case AMBA_LOGIKA: return amba_int(v.as.b ? 1 : 0);
        case AMBA_TEKS: return amba_int(amba_text_to_int((AmbaString *)v.as.ptr, "teks"));
        case AMBA_KOSONG: return amba_int(0);
        default: amba_throw_text("nilai %s ora bisa dadi angka", amba_kind_name(v));
        }
    }
    if (strcmp(type, "desimal") == 0) {
        switch (v.kind) {
        case AMBA_DESIMAL: return v;
        case AMBA_ANGKA: return amba_des((double)v.as.i);
        case AMBA_LOGIKA: return amba_des(v.as.b ? 1.0 : 0.0);
        case AMBA_TEKS: return amba_des(amba_text_to_double((AmbaString *)v.as.ptr, "teks"));
        case AMBA_KOSONG: return amba_des(0.0);
        default: amba_throw_text("nilai %s ora bisa dadi desimal", amba_kind_name(v));
        }
    }
    if (strcmp(type, "teks") == 0) {
        return amba_to_text(v);
    }
    if (strcmp(type, "logika") == 0) {
        return amba_logika(amba_truthy(v));
    }
    if (strcmp(type, "larik") == 0) {
        if (v.kind == AMBA_LARIK) {
            return v;
        }
        if (v.kind == AMBA_TEKS) {
            AmbaString *s = (AmbaString *)v.as.ptr;
            AmbaArray *a = amba_arr_new();
            for (size_t i = 0; i < s->len; i++) {
                amba_arr_push_raw(a, amba_buf_to_text(s->data + i, 1));
            }
            return amba_larik(a);
        }
        amba_throw_text("nilai %s ora bisa dadi larik", amba_kind_name(v));
    }
    if (strcmp(type, "objek") == 0) {
        if (v.kind == AMBA_OBJEK) {
            return v;
        }
        amba_throw_text("nilai %s ora bisa dadi objek", amba_kind_name(v));
    }
    if (strcmp(type, "kosong") == 0) {
        return amba_null();
    }
    if (strcmp(type, "janji") == 0) {
        if (v.kind == AMBA_JANJI) {
            return v;
        }
        amba_throw_text("nilai %s dudu janji", amba_kind_name(v));
    }
    if (strcmp(type, "penunjuk") == 0 || strcmp(type, "pinjaman") == 0) {
        if (v.kind == AMBA_PENUNJUK) {
            return v;
        }
        amba_throw_text("nilai %s dudu %s", amba_kind_name(v), type);
    }
    amba_throw_text("tipe '%s' ora dingerteni", type);
}


static void amba_check_enum(AmbaValue v, const char *type,
                            const long long *ids, size_t n,
                            const char *what) {
    if (v.kind == AMBA_ANGKA) {
        for (size_t i = 0; i < n; i++) {
            if (v.as.i == ids[i]) {
                return;
            }
        }
    }
    amba_throw_text("%s kudu %s, dudu %s", what, type, amba_kind_name(v));
}
