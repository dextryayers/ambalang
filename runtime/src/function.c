/* ------------------------------------------------------------
 * Nilai fungsi lan trampolin panggilan
 *
 * Fungsi Ambalang duwe signature seragam (argc, argv). Nilai fungsi
 * nyimpen kode lan environment sing dijupuk kanthi nilai nalika lambda
 * digawe. Trampolin masang environment kasebut sajrone panggilan.
 * ------------------------------------------------------------ */

static _Thread_local AmbaValue *amba_env_current = NULL;
static _Thread_local int amba_env_len = 0;

static AmbaValue amba_fungsi(AmbaFnCode code, AmbaValue *env, int env_len) {
    if (code == NULL) {
        amba_throw_text("kode fungsi kosong");
    }
    if (env_len < 0) {
        amba_throw_text("ukuran env fungsi ora valid");
    }
    AmbaFunction *f = (AmbaFunction *)calloc(1, sizeof(AmbaFunction));
    if (!f) {
        amba_throw_text("memori entek");
    }
    f->code = code;
    f->env_len = env_len;
    if (env_len > 0) {
        size_t bytes;
        if (!amba_size_mul((size_t)env_len, sizeof(AmbaValue), &bytes)) {
            amba_throw_text("ukuran env fungsi ngluwihi wates");
        }
        f->env = (AmbaValue *)malloc(bytes);
        if (!f->env) {
            amba_throw_text("memori entek");
        }
        memcpy(f->env, env, bytes);
    }
    AmbaValue v;
    v.kind = AMBA_FUNGSI;
    v.as.ptr = f;
    return v;
}

static AmbaValue amba_panggil_fungsi(AmbaValue fn, int argc, AmbaValue *argv) {
    if (fn.kind == AMBA_PY) {
        return amba_py_call_value(fn, argc, argv);
    }
    if (fn.kind != AMBA_FUNGSI || fn.as.ptr == NULL) {
        amba_throw_text("nilai iki dudu fungsi");
    }
    AmbaFunction *f = (AmbaFunction *)fn.as.ptr;
    AmbaValue *prev_env = amba_env_current;
    int prev_len = amba_env_len;
    amba_env_current = f->env;
    amba_env_len = f->env_len;
    AmbaValue hasil = f->code(argc, argv);
    amba_env_current = prev_env;
    amba_env_len = prev_len;
    return hasil;
}

static AmbaValue amba_capture_jupuk(int index) {
    if (index < 0 || index >= amba_env_len) {
        amba_throw_text("indeks env fungsi ora valid: %d", index);
    }
    return amba_env_current[index];
}
