/* ------------------------------------------------------------
 * Konstruktor nilai
 * ------------------------------------------------------------ */

static AmbaValue amba_null(void) {
    AmbaValue v;
    v.kind = AMBA_KOSONG;
    v.as.ptr = NULL;
    return v;
}

static AmbaValue amba_int(long long n) {
    AmbaValue v;
    v.kind = AMBA_ANGKA;
    v.as.i = n;
    return v;
}

static AmbaValue amba_des(double n) {
    AmbaValue v;
    v.kind = AMBA_DESIMAL;
    v.as.d = n;
    return v;
}

static AmbaValue amba_logika(int b) {
    AmbaValue v;
    v.kind = AMBA_LOGIKA;
    v.as.b = b ? 1 : 0;
    return v;
}

static AmbaValue amba_teks(AmbaString *s) {
    AmbaValue v;
    v.kind = AMBA_TEKS;
    v.as.ptr = s;
    return v;
}

static AmbaValue amba_teks_statis(AmbaString *s) {
    return amba_teks(s);
}

static AmbaValue amba_larik(AmbaArray *a) {
    AmbaValue v;
    v.kind = AMBA_LARIK;
    v.as.ptr = a;
    return v;
}

static AmbaValue amba_objek(AmbaMap *m) {
    AmbaValue v;
    v.kind = AMBA_OBJEK;
    v.as.ptr = m;
    return v;
}

static AmbaValue amba_instance(AmbaInstance *in) {
    AmbaValue v;
    v.kind = AMBA_INSTANCE;
    v.as.ptr = in;
    return v;
}

static AmbaValue amba_janji(AmbaPromise *p) {
    AmbaValue v;
    v.kind = AMBA_JANJI;
    v.as.ptr = p;
    return v;
}

static AmbaValue amba_penunjuk(AmbaPointer *p) {
    AmbaValue v;
    v.kind = AMBA_PENUNJUK;
    v.as.ptr = p;
    return v;
}

