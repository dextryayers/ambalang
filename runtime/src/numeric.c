/* ------------------------------------------------------------
 * Builtin numerik
 * ------------------------------------------------------------ */

static AmbaValue amba_num_akar(AmbaValue v) {
    return amba_des(sqrt(amba_number(v, "akar")));
}

static AmbaValue amba_num_mutlak(AmbaValue v) {
    if (v.kind == AMBA_ANGKA) {
        long long n = v.as.i;
        return amba_int(n < 0 ? (long long)(0ULL - (unsigned long long)n) : n);
    }
    return amba_des(fabs(amba_number(v, "mutlak")));
}

static AmbaValue amba_num_lantai(AmbaValue v) {
    return amba_int((long long)floor(amba_number(v, "lantai")));
}

static AmbaValue amba_num_langit(AmbaValue v) {
    return amba_int((long long)ceil(amba_number(v, "langit")));
}

static AmbaValue amba_num_bulat(AmbaValue v) {
    return amba_int((long long)round(amba_number(v, "bulat")));
}

static AmbaValue amba_num_min(AmbaValue a, AmbaValue b) {
    if (a.kind == AMBA_ANGKA && b.kind == AMBA_ANGKA) {
        return amba_int(a.as.i < b.as.i ? a.as.i : b.as.i);
    }
    return amba_des(fmin(amba_number(a, "min"), amba_number(b, "min")));
}

static AmbaValue amba_num_maks(AmbaValue a, AmbaValue b) {
    if (a.kind == AMBA_ANGKA && b.kind == AMBA_ANGKA) {
        return amba_int(a.as.i > b.as.i ? a.as.i : b.as.i);
    }
    return amba_des(fmax(amba_number(a, "maks"), amba_number(b, "maks")));
}

static AmbaValue amba_num_sin(AmbaValue v) {
    return amba_des(sin(amba_number(v, "sin")));
}

static AmbaValue amba_num_cos(AmbaValue v) {
    return amba_des(cos(amba_number(v, "cos")));
}

static AmbaValue amba_num_tan(AmbaValue v) {
    return amba_des(tan(amba_number(v, "tan")));
}

static AmbaValue amba_num_atan2(AmbaValue y, AmbaValue x) {
    return amba_des(atan2(amba_number(y, "atan2"), amba_number(x, "atan2")));
}

static AmbaValue amba_num_log(AmbaValue v) {
    return amba_des(log(amba_number(v, "log")));
}

static AmbaValue amba_num_exp(AmbaValue v) {
    return amba_des(exp(amba_number(v, "exp")));
}
