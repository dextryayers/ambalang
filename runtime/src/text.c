/* ------------------------------------------------------------
 * Builtin teks
 * ------------------------------------------------------------ */

static AmbaString *amba_text_arg(AmbaValue v, const char *what) {
    if (v.kind != AMBA_TEKS) {
        amba_throw_text("%s butuh teks", what);
    }
    return (AmbaString *)v.as.ptr;
}

static AmbaValue amba_text_gedhe(AmbaValue v) {
    AmbaString *s = amba_text_arg(v, "gedhe");
    char *out = (char *)malloc(s->len + 1);
    if (!out) {
        amba_throw_text("memori entek");
    }
    for (size_t i = 0; i < s->len; i++) {
        out[i] = (char)toupper((unsigned char)s->data[i]);
    }
    out[s->len] = '\0';
    AmbaValue r = amba_buf_to_text(out, s->len);
    free(out);
    return r;
}

static AmbaValue amba_text_cilik(AmbaValue v) {
    AmbaString *s = amba_text_arg(v, "cilik");
    char *out = (char *)malloc(s->len + 1);
    if (!out) {
        amba_throw_text("memori entek");
    }
    for (size_t i = 0; i < s->len; i++) {
        out[i] = (char)tolower((unsigned char)s->data[i]);
    }
    out[s->len] = '\0';
    AmbaValue r = amba_buf_to_text(out, s->len);
    free(out);
    return r;
}

static AmbaValue amba_text_trim(AmbaValue v) {
    AmbaString *s = amba_text_arg(v, "trim");
    size_t start = 0;
    size_t end = s->len;
    while (start < end && isspace((unsigned char)s->data[start])) {
        start++;
    }
    while (end > start && isspace((unsigned char)s->data[end - 1])) {
        end--;
    }
    return amba_buf_to_text(s->data + start, end - start);
}

static AmbaValue amba_text_pecah(AmbaValue text, AmbaValue sep) {
    AmbaString *s = amba_text_arg(text, "pecah");
    AmbaString *d = amba_text_arg(sep, "pecah");
    AmbaArray *out = amba_arr_new();
    if (d->len == 0) {
        for (size_t i = 0; i < s->len; i++) {
            amba_arr_push_raw(out, amba_buf_to_text(s->data + i, 1));
        }
        return amba_larik(out);
    }
    size_t start = 0;
    size_t i = 0;
    while (i + d->len <= s->len) {
        if (memcmp(s->data + i, d->data, d->len) == 0) {
            amba_arr_push_raw(out, amba_buf_to_text(s->data + start, i - start));
            i += d->len;
            start = i;
        } else {
            i++;
        }
    }
    amba_arr_push_raw(out, amba_buf_to_text(s->data + start, s->len - start));
    return amba_larik(out);
}

static AmbaValue amba_text_gabung(AmbaValue arr, AmbaValue sep) {
    if (arr.kind != AMBA_LARIK) {
        amba_throw_text("gabung butuh larik");
    }
    AmbaString *d = amba_text_arg(sep, "gabung");
    AmbaArray *a = (AmbaArray *)arr.as.ptr;
    AmbaBuf b = {0};
    for (size_t i = 0; i < a->len; i++) {
        if (i > 0) {
            amba_buf_put(&b, d->data, d->len);
        }
        AmbaValue t = amba_to_text(a->data[i]);
        AmbaString *ts = (AmbaString *)t.as.ptr;
        amba_buf_put(&b, ts->data, ts->len);
    }
    AmbaValue out = amba_buf_to_text(b.data ? b.data : "", b.len);
    free(b.data);
    return out;
}

static AmbaValue amba_text_ganti(AmbaValue text, AmbaValue from, AmbaValue to) {
    AmbaString *s = amba_text_arg(text, "ganti");
    AmbaString *f = amba_text_arg(from, "ganti");
    AmbaString *t = amba_text_arg(to, "ganti");
    if (f->len == 0) {
        return text;
    }
    AmbaBuf b = {0};
    size_t i = 0;
    while (i < s->len) {
        if (i + f->len <= s->len && memcmp(s->data + i, f->data, f->len) == 0) {
            amba_buf_put(&b, t->data, t->len);
            i += f->len;
        } else {
            amba_buf_putc(&b, s->data[i]);
            i++;
        }
    }
    AmbaValue out = amba_buf_to_text(b.data ? b.data : "", b.len);
    free(b.data);
    return out;
}

static AmbaValue amba_text_golek(AmbaValue text, AmbaValue sub) {
    AmbaString *s = amba_text_arg(text, "golek");
    AmbaString *p = amba_text_arg(sub, "golek");
    if (p->len == 0) {
        return amba_int(0);
    }
    if (p->len > s->len) {
        return amba_int(-1);
    }
    for (size_t i = 0; i + p->len <= s->len; i++) {
        if (memcmp(s->data + i, p->data, p->len) == 0) {
            return amba_int((long long)i);
        }
    }
    return amba_int(-1);
}

static AmbaValue amba_text_wiwiti(AmbaValue text, AmbaValue prefix) {
    AmbaString *s = amba_text_arg(text, "wiwiti");
    AmbaString *p = amba_text_arg(prefix, "wiwiti");
    return amba_logika(p->len <= s->len && memcmp(s->data, p->data, p->len) == 0);
}

static AmbaValue amba_text_pungkasan(AmbaValue text, AmbaValue suffix) {
    AmbaString *s = amba_text_arg(text, "pungkasan");
    AmbaString *p = amba_text_arg(suffix, "pungkasan");
    return amba_logika(p->len <= s->len &&
                       memcmp(s->data + (s->len - p->len), p->data, p->len) == 0);
}

static AmbaValue amba_text_angka_dari(AmbaValue v) {
    AmbaString *s = amba_text_arg(v, "angka_dari");
    return amba_int(amba_text_to_int(s, "angka_dari"));
}

static AmbaValue amba_text_desimal_dari(AmbaValue v) {
    AmbaString *s = amba_text_arg(v, "desimal_dari");
    return amba_des(amba_text_to_double(s, "desimal_dari"));
}
