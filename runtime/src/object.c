/* ------------------------------------------------------------
 * Kelas dan objek
 * ------------------------------------------------------------ */

static AmbaFieldMeta *amba_find_field_meta(AmbaClass *cls, const char *name,
                                           AmbaClass **declaring) {
    for (AmbaClass *c = cls; c != NULL; c = c->parent) {
        for (size_t i = 0; i < c->field_count; i++) {
            if (strcmp(c->fields[i].name, name) == 0) {
                if (declaring) *declaring = c;
                return (AmbaFieldMeta *)&c->fields[i];
            }
        }
    }
    return NULL;
}

static AmbaMethodMeta *amba_find_method_meta(AmbaClass *cls, const char *name,
                                             AmbaClass **declaring) {
    for (AmbaClass *c = cls; c != NULL; c = c->parent) {
        for (size_t i = 0; i < c->method_count; i++) {
            if (strcmp(c->methods[i].name, name) == 0) {
                if (declaring) *declaring = c;
                return (AmbaMethodMeta *)&c->methods[i];
            }
        }
    }
    return NULL;
}

static void amba_check_access(int access, AmbaClass *declaring, AmbaClass *caller,
                              const char *what, const char *name) {
    if (access == AMBA_UMUM) return;
    if (access == AMBA_PRIBADI) {
        if (caller != declaring) {
            amba_throw_text("%s '%s' iku pribadi", what, name);
        }
        return;
    }
    if (access == AMBA_TERLINDUNGI) {
        if (caller == NULL || !amba_is_subclass(caller, declaring)) {
            amba_throw_text("%s '%s' iku terlindungi", what, name);
        }
        return;
    }
}

static AmbaValue amba_new_instance(AmbaClass *cls) {
    AmbaInstance *in = (AmbaInstance *)malloc(sizeof(AmbaInstance));
    if (!in) {
        amba_throw_text("memori entek");
    }
    in->cls = cls;
    in->fields = *amba_map_new();
    return amba_instance(in);
}

static AmbaClass *amba_instance_class(AmbaValue inst) {
    if (inst.kind != AMBA_INSTANCE) {
        return NULL;
    }
    return ((AmbaInstance *)inst.as.ptr)->cls;
}

static AmbaValue *amba_instance_slot(AmbaValue inst, const char *name, int create) {
    AmbaInstance *in = (AmbaInstance *)inst.as.ptr;
    AmbaValue *slot = amba_map_get(&in->fields, name, strlen(name));
    if (slot == NULL && create) {
        amba_map_set(&in->fields, name, strlen(name), amba_null());
        slot = amba_map_get(&in->fields, name, strlen(name));
    }
    return slot;
}

static void amba_init_field(AmbaValue inst, const char *name, AmbaValue val) {
    if (inst.kind != AMBA_INSTANCE) {
        amba_throw_text("inisialisasi field mung kanggo instance");
    }
    amba_instance_slot(inst, name, 1);
    AmbaValue *slot = amba_instance_slot(inst, name, 1);
    *slot = val;
}

static AmbaValue amba_field_get(AmbaValue obj, const char *name, AmbaClass *caller) {
    if (obj.kind == AMBA_PY) {
        return amba_py_field_get(obj, name);
    }
    if (obj.kind == AMBA_OBJEK) {
        AmbaMap *m = (AmbaMap *)obj.as.ptr;
        AmbaValue *slot = amba_map_get(m, name, strlen(name));
        return slot != NULL ? *slot : amba_null();
    }
    if (obj.kind != AMBA_INSTANCE) {
        amba_throw_text("field '%s' mung ana ing objek/instance", name);
    }
    AmbaClass *declaring = NULL;
    AmbaFieldMeta *meta = amba_find_field_meta(((AmbaInstance *)obj.as.ptr)->cls, name, &declaring);
    if (meta == NULL) {
        amba_throw_text("field '%s' ora ana", name);
    }
    amba_check_access(meta->access, declaring, caller, "field", name);
    AmbaValue *slot = amba_instance_slot(obj, name, 0);
    return slot != NULL ? *slot : amba_null();
}

static AmbaValue amba_field_set(AmbaValue obj, const char *name, AmbaValue val,
                                AmbaClass *caller) {
    if (obj.kind == AMBA_PY) {
        return amba_py_field_set(obj, name, val);
    }
    if (obj.kind == AMBA_OBJEK) {
        amba_map_set((AmbaMap *)obj.as.ptr, name, strlen(name), val);
        return val;
    }
    if (obj.kind != AMBA_INSTANCE) {
        amba_throw_text("field '%s' mung ana ing objek/instance", name);
    }
    AmbaClass *declaring = NULL;
    AmbaFieldMeta *meta = amba_find_field_meta(((AmbaInstance *)obj.as.ptr)->cls, name, &declaring);
    if (meta == NULL) {
        amba_throw_text("field '%s' ora ana", name);
    }
    amba_check_access(meta->access, declaring, caller, "field", name);
    if (!meta->mutable) {
        amba_throw_text("field '%s' iku saklek", name);
    }
    amba_instance_slot(obj, name, 1);
    AmbaValue *slot = amba_instance_slot(obj, name, 1);
    *slot = val;
    return val;
}

static AmbaValue *amba_field_cell(AmbaValue obj, const char *name, AmbaClass *caller) {
    if (obj.kind == AMBA_OBJEK) {
        AmbaMap *m = (AmbaMap *)obj.as.ptr;
        AmbaValue *slot = amba_map_get(m, name, strlen(name));
        if (slot == NULL) {
            amba_map_set(m, name, strlen(name), amba_null());
            slot = amba_map_get(m, name, strlen(name));
        }
        return slot;
    }
    if (obj.kind != AMBA_INSTANCE) {
        amba_throw_text("field '%s' mung ana ing objek/instance", name);
    }
    AmbaClass *declaring = NULL;
    AmbaFieldMeta *meta = amba_find_field_meta(((AmbaInstance *)obj.as.ptr)->cls, name, &declaring);
    if (meta == NULL) {
        amba_throw_text("field '%s' ora ana", name);
    }
    amba_check_access(meta->access, declaring, caller, "field", name);
    amba_instance_slot(obj, name, 1);
    return amba_instance_slot(obj, name, 1);
}

static void amba_check_method_arity(const char *kind, const char *name,
                                    const AmbaMethodMeta *meta, int argc) {
    if (argc >= meta->min_arity && (meta->max_arity < 0 || argc <= meta->max_arity)) {
        return;
    }
    if (meta->max_arity < 0) {
        amba_throw_text("%s '%s' butuh paling sethithik %d argumen, diwenehi %d",
                        kind, name, meta->min_arity, argc);
    } else if (meta->min_arity == meta->max_arity) {
        amba_throw_text("%s '%s' butuh %d argumen, diwenehi %d",
                        kind, name, meta->min_arity, argc);
    } else {
        amba_throw_text("%s '%s' butuh %d nganti %d argumen, diwenehi %d",
                        kind, name, meta->min_arity, meta->max_arity, argc);
    }
}

static AmbaValue amba_method_call_from(AmbaValue obj, AmbaClass *start, const char *name,
                                       int argc, AmbaValue *argv, AmbaClass *caller) {
    if (obj.kind != AMBA_INSTANCE) {
        amba_throw_text("metode '%s' mung kanggo instance", name);
    }
    AmbaClass *declaring = NULL;
    AmbaMethodMeta *meta = amba_find_method_meta(start, name, &declaring);
    if (meta == NULL) {
        amba_throw_text("metode '%s' ora ana", name);
    }
    amba_check_access(meta->access, declaring, caller, "metode", name);
    amba_check_method_arity("metode", name, meta, argc);
    return meta->fn(obj, argc, argv);
}

static AmbaValue amba_method_call(AmbaValue obj, const char *name, int argc,
                                  AmbaValue *argv, AmbaClass *caller) {
    if (obj.kind == AMBA_PY) {
        return amba_py_method_call(obj, name, argc, argv);
    }
    if (obj.kind != AMBA_INSTANCE) {
        amba_throw_text("metode '%s' mung kanggo instance", name);
    }
    AmbaClass *cls = ((AmbaInstance *)obj.as.ptr)->cls;
    return amba_method_call_from(obj, cls, name, argc, argv, caller);
}

static AmbaValue amba_method_call_kw(AmbaValue obj, const char *name, int argc,
                                     AmbaValue *argv, AmbaValue kwargs,
                                     AmbaClass *caller) {
    if (obj.kind == AMBA_PY) {
        AmbaArray *arr = amba_arr_new();
        for (int i = 0; i < argc; i++) {
            amba_arr_push_raw(arr, argv[i]);
        }
        return amba_py_panggil_kw(obj, amba_text(name), amba_larik(arr), kwargs);
    }
    if (kwargs.kind == AMBA_OBJEK && ((AmbaMap *)kwargs.as.ptr)->len == 0) {
        return amba_method_call(obj, name, argc, argv, caller);
    }
    amba_throw_text("metode '%s' ora ndhukung argumen jeneng", name);
}


static AmbaValue amba_construct_from(AmbaValue inst, AmbaClass *start, int argc,
                                     AmbaValue *argv, AmbaClass *caller) {
    if (inst.kind != AMBA_INSTANCE) {
        amba_throw_text(" konstruksi butuh instance");
    }
    AmbaClass *declaring = NULL;
    AmbaMethodMeta *meta = amba_find_method_meta(start, "anyar", &declaring);
    if (meta == NULL) {
        if (argc != 0) {
            amba_throw_text("kelas ora duwe konstruktor kanggo %d argumen", argc);
        }
        return inst;
    }
    amba_check_access(meta->access, declaring, caller, "konstruktor", declaring->name);
    amba_check_method_arity("konstruktor", declaring->name, meta, argc);
    meta->fn(inst, argc, argv);
    return inst;
}

static AmbaValue amba_construct(AmbaValue inst, int argc, AmbaValue *argv,
                                AmbaClass *caller) {
    if (inst.kind != AMBA_INSTANCE) {
        amba_throw_text("konstruksi butuh instance");
    }
    return amba_construct_from(inst, ((AmbaInstance *)inst.as.ptr)->cls, argc, argv, caller);
}

