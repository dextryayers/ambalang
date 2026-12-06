/* ------------------------------------------------------------
 * Builtin berkas
 * ------------------------------------------------------------ */

static AmbaValue amba_file_waca(AmbaValue path) {
    AmbaString *p = amba_text_arg(path, "waca_berkas");
    FILE *f = amba_fopen(p->data, "rb");
    if (f == NULL) {
        amba_throw_text("ora bisa mbukak berkas '%s'", p->data);
    }
    AmbaBuf b = {0};
    char chunk[4096];
    size_t n;
    while ((n = fread(chunk, 1, sizeof(chunk), f)) > 0) {
        amba_buf_put(&b, chunk, n);
    }
    if (ferror(f)) {
        fclose(f);
        free(b.data);
        amba_throw_text("gagal maca berkas '%s'", p->data);
    }
    fclose(f);
    AmbaValue out = amba_buf_to_text(b.data ? b.data : "", b.len);
    free(b.data);
    return out;
}

static AmbaValue amba_file_tulis(AmbaValue path, AmbaValue content) {
    AmbaString *p = amba_text_arg(path, "tulis_berkas");
    AmbaString *c = amba_text_arg(content, "tulis_berkas");
    FILE *f = amba_fopen(p->data, "wb");
    if (f == NULL) {
        amba_throw_text("ora bisa nulis berkas '%s'", p->data);
    }
    if (c->len > 0 && fwrite(c->data, 1, c->len, f) != c->len) {
        fclose(f);
        amba_throw_text("gagal nulis berkas '%s'", p->data);
    }
    fclose(f);
    return amba_null();
}

static AmbaValue amba_file_ana(AmbaValue path) {
    AmbaString *p = amba_text_arg(path, "ana_berkas");
    return amba_logika(amba_file_exists(p->data));
}

static AmbaValue amba_file_busak(AmbaValue path) {
    AmbaString *p = amba_text_arg(path, "busak_berkas");
    return amba_logika(amba_remove(p->data) == 0);
}
