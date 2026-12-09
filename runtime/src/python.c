/* ------------------------------------------------------------
 * Jembatan Python
 *
 * CPython dimuat kanthi dlopen nalika panggunaan kapisan, mula program
 * Ambalang sing ora nganggo py_* ora butuh Python babar pisan. Header
 * Python ora dibutuhake: kabeh simbol diselukake liwat dlsym.
 * ------------------------------------------------------------ */

#ifdef _WIN32
#include <windows.h>
static void *amba_dl_open(const char *name) {
    return (void *)LoadLibraryA(name);
}
static void *amba_dl_sym(void *lib, const char *name) {
    return (void *)GetProcAddress((HMODULE)lib, name);
}
static void amba_dl_close(void *lib) {
    FreeLibrary((HMODULE)lib);
}
#else
#include <dlfcn.h>
static void *amba_dl_open(const char *name) {
    return dlopen(name, RTLD_NOW | RTLD_GLOBAL);
}
static void *amba_dl_sym(void *lib, const char *name) {
    return dlsym(lib, name);
}
static void amba_dl_close(void *lib) {
    dlclose(lib);
}
#endif

typedef struct _object PyObject;
typedef ptrdiff_t Py_ssize_t;

static void *amba_py_lib;
static int amba_py_state; /* 0 durung dimuat, 1 siap, -1 gagal */

static void (*amba_py_initialize)(void);
static int (*amba_py_is_initialized)(void);
static PyObject *(*amba_py_import)(const char *);
static PyObject *(*amba_py_getattr)(PyObject *, const char *);
static int (*amba_py_setattr)(PyObject *, const char *, PyObject *);
static PyObject *(*amba_py_call)(PyObject *, PyObject *, PyObject *);
static PyObject *(*amba_py_tuple_new)(Py_ssize_t);
static int (*amba_py_tuple_set)(PyObject *, Py_ssize_t, PyObject *);
static PyObject *(*amba_py_unicode_from)(const char *);
static const char *(*amba_py_unicode_utf8)(PyObject *);
static PyObject *(*amba_py_long_from)(long long);
static long long (*amba_py_long_as)(PyObject *);
static PyObject *(*amba_py_float_from)(double);
static double (*amba_py_float_as)(PyObject *);
static PyObject *(*amba_py_bool_from)(long);
static PyObject *(*amba_py_list_new)(Py_ssize_t);
static int (*amba_py_list_set)(PyObject *, Py_ssize_t, PyObject *);
static Py_ssize_t (*amba_py_list_size)(PyObject *);
static Py_ssize_t (*amba_py_tuple_size)(PyObject *);
static PyObject *(*amba_py_tuple_get)(PyObject *, Py_ssize_t);
static PyObject *(*amba_py_list_get)(PyObject *, Py_ssize_t);
static PyObject *(*amba_py_dict_new)(void);
static int (*amba_py_dict_set)(PyObject *, const char *, PyObject *);
static PyObject *(*amba_py_dict_get)(PyObject *, const char *);
static Py_ssize_t (*amba_py_dict_size)(PyObject *);
static int (*amba_py_dict_next)(PyObject *, Py_ssize_t *, PyObject **, PyObject **);
static PyObject *(*amba_py_object_str)(PyObject *);
static PyObject *(*amba_py_object_repr)(PyObject *);
static int (*amba_py_has_attr)(PyObject *, const char *);
static PyObject *(*amba_py_type_of)(PyObject *);
static PyObject *(*amba_py_getitem)(PyObject *, PyObject *);
static int (*amba_py_setitem)(PyObject *, PyObject *, PyObject *);
static Py_ssize_t (*amba_py_length)(PyObject *);
static int (*amba_py_richcompare)(PyObject *, PyObject *, int);
static int (*amba_py_is_true)(PyObject *);
static void (*amba_py_incref)(PyObject *);
static void (*amba_py_decref)(PyObject *);
static PyObject *(*amba_py_err_occurred)(void);
static void (*amba_py_err_fetch)(PyObject **, PyObject **, PyObject **);
static void (*amba_py_err_normalize)(PyObject **, PyObject **, PyObject **);
static void (*amba_py_err_clear)(void);

static PyObject *amba_py_none;
static PyObject *amba_py_true;
static PyObject *amba_py_false;

typedef struct {
    PyObject **items;
    size_t len;
    size_t cap;
} AmbaPyHandles;

static AmbaPyHandles amba_py_handles;

static void amba_py_load(void) {
    if (amba_py_state != 0) {
        return;
    }
    static const char *names[] = {
#ifdef _WIN32
        "python314.dll",
        "python313.dll",
        "python312.dll",
        "python311.dll",
        "python310.dll",
        "python39.dll",
        "python38.dll",
        "python3.dll",
#elif defined(__APPLE__)
        "libpython3.14.dylib",
        "libpython3.13.dylib",
        "libpython3.12.dylib",
        "libpython3.11.dylib",
        "libpython3.10.dylib",
        "libpython3.9.dylib",
        "libpython3.8.dylib",
        "libpython3.dylib",
#else
        "libpython3.14.so.1.0",
        "libpython3.13.so.1.0",
        "libpython3.12.so.1.0",
        "libpython3.11.so.1.0",
        "libpython3.10.so.1.0",
        "libpython3.9.so.1.0",
        "libpython3.8.so.1.0",
        "libpython3.so",
#endif
        NULL,
    };
    const char *env = getenv("AMBALANG_PYTHON_LIB");
    if (env != NULL && env[0] != '\0') {
        amba_py_lib = amba_dl_open(env);
    }
    for (int i = 0; amba_py_lib == NULL && names[i] != NULL; i++) {
        amba_py_lib = amba_dl_open(names[i]);
    }
    if (amba_py_lib == NULL) {
        amba_py_state = -1;
        return;
    }

    amba_py_initialize = (void (*)(void))amba_dl_sym(amba_py_lib, "Py_Initialize");
    amba_py_is_initialized = (int (*)(void))amba_dl_sym(amba_py_lib, "Py_IsInitialized");
    amba_py_import = (PyObject * (*)(const char *)) amba_dl_sym(amba_py_lib, "PyImport_ImportModule");
    amba_py_getattr = (PyObject * (*)(PyObject *, const char *)) amba_dl_sym(amba_py_lib, "PyObject_GetAttrString");
    amba_py_setattr = (int (*)(PyObject *, const char *, PyObject *))amba_dl_sym(amba_py_lib, "PyObject_SetAttrString");
    amba_py_call = (PyObject * (*)(PyObject *, PyObject *, PyObject *)) amba_dl_sym(amba_py_lib, "PyObject_Call");
    amba_py_tuple_new = (PyObject * (*)(Py_ssize_t)) amba_dl_sym(amba_py_lib, "PyTuple_New");
    amba_py_tuple_set = (int (*)(PyObject *, Py_ssize_t, PyObject *))amba_dl_sym(amba_py_lib, "PyTuple_SetItem");
    amba_py_unicode_from = (PyObject * (*)(const char *)) amba_dl_sym(amba_py_lib, "PyUnicode_FromString");
    amba_py_unicode_utf8 = (const char *(*)(PyObject *))amba_dl_sym(amba_py_lib, "PyUnicode_AsUTF8");
    amba_py_long_from = (PyObject * (*)(long long)) amba_dl_sym(amba_py_lib, "PyLong_FromLongLong");
    amba_py_long_as = (long long (*)(PyObject *))amba_dl_sym(amba_py_lib, "PyLong_AsLongLong");
    amba_py_float_from = (PyObject * (*)(double)) amba_dl_sym(amba_py_lib, "PyFloat_FromDouble");
    amba_py_float_as = (double (*)(PyObject *))amba_dl_sym(amba_py_lib, "PyFloat_AsDouble");
    amba_py_bool_from = (PyObject * (*)(long)) amba_dl_sym(amba_py_lib, "PyBool_FromLong");
    amba_py_list_new = (PyObject * (*)(Py_ssize_t)) amba_dl_sym(amba_py_lib, "PyList_New");
    amba_py_list_set = (int (*)(PyObject *, Py_ssize_t, PyObject *))amba_dl_sym(amba_py_lib, "PyList_SetItem");
    amba_py_list_size = (Py_ssize_t(*)(PyObject *))amba_dl_sym(amba_py_lib, "PyList_Size");
    amba_py_tuple_size = (Py_ssize_t(*)(PyObject *))amba_dl_sym(amba_py_lib, "PyTuple_Size");
    amba_py_tuple_get = (PyObject * (*)(PyObject *, Py_ssize_t)) amba_dl_sym(amba_py_lib, "PyTuple_GetItem");
    amba_py_list_get = (PyObject * (*)(PyObject *, Py_ssize_t)) amba_dl_sym(amba_py_lib, "PyList_GetItem");
    amba_py_dict_new = (PyObject * (*)(void))amba_dl_sym(amba_py_lib, "PyDict_New");
    amba_py_dict_set = (int (*)(PyObject *, const char *, PyObject *))amba_dl_sym(amba_py_lib, "PyDict_SetItemString");
    amba_py_dict_get = (PyObject * (*)(PyObject *, const char *)) amba_dl_sym(amba_py_lib, "PyDict_GetItemString");
    amba_py_dict_size = (Py_ssize_t(*)(PyObject *))amba_dl_sym(amba_py_lib, "PyDict_Size");
    amba_py_dict_next = (int (*)(PyObject *, Py_ssize_t *, PyObject **, PyObject **))amba_dl_sym(amba_py_lib, "PyDict_Next");
    amba_py_object_str = (PyObject * (*)(PyObject *)) amba_dl_sym(amba_py_lib, "PyObject_Str");
    amba_py_object_repr = (PyObject * (*)(PyObject *)) amba_dl_sym(amba_py_lib, "PyObject_Repr");
    amba_py_has_attr = (int (*)(PyObject *, const char *))amba_dl_sym(amba_py_lib, "PyObject_HasAttrString");
    amba_py_type_of = (PyObject * (*)(PyObject *)) amba_dl_sym(amba_py_lib, "PyObject_Type");
    amba_py_getitem = (PyObject * (*)(PyObject *, PyObject *)) amba_dl_sym(amba_py_lib, "PyObject_GetItem");
    amba_py_setitem = (int (*)(PyObject *, PyObject *, PyObject *))amba_dl_sym(amba_py_lib, "PyObject_SetItem");
    amba_py_length = (Py_ssize_t(*)(PyObject *))amba_dl_sym(amba_py_lib, "PyObject_Length");
    amba_py_richcompare = (int (*)(PyObject *, PyObject *, int))amba_dl_sym(amba_py_lib, "PyObject_RichCompareBool");
    amba_py_is_true = (int (*)(PyObject *))amba_dl_sym(amba_py_lib, "PyObject_IsTrue");
    amba_py_incref = (void (*)(PyObject *))amba_dl_sym(amba_py_lib, "Py_IncRef");
    amba_py_decref = (void (*)(PyObject *))amba_dl_sym(amba_py_lib, "Py_DecRef");
    amba_py_err_occurred = (PyObject * (*)(void)) amba_dl_sym(amba_py_lib, "PyErr_Occurred");
    amba_py_err_fetch = (void (*)(PyObject **, PyObject **, PyObject **))amba_dl_sym(amba_py_lib, "PyErr_Fetch");
    amba_py_err_normalize = (void (*)(PyObject **, PyObject **, PyObject **))amba_dl_sym(amba_py_lib, "PyErr_NormalizeException");
    amba_py_err_clear = (void (*)(void))amba_dl_sym(amba_py_lib, "PyErr_Clear");

    amba_py_none = (PyObject *)amba_dl_sym(amba_py_lib, "_Py_NoneStruct");
    amba_py_true = (PyObject *)amba_dl_sym(amba_py_lib, "_Py_TrueStruct");
    amba_py_false = (PyObject *)amba_dl_sym(amba_py_lib, "_Py_FalseStruct");

    if (amba_py_initialize == NULL || amba_py_is_initialized == NULL ||
        amba_py_import == NULL || amba_py_getattr == NULL ||
        amba_py_call == NULL || amba_py_tuple_new == NULL ||
        amba_py_tuple_set == NULL || amba_py_unicode_from == NULL ||
        amba_py_unicode_utf8 == NULL || amba_py_long_from == NULL ||
        amba_py_long_as == NULL || amba_py_float_from == NULL ||
        amba_py_float_as == NULL || amba_py_list_new == NULL ||
        amba_py_list_set == NULL || amba_py_list_size == NULL ||
        amba_py_list_get == NULL || amba_py_dict_new == NULL ||
        amba_py_dict_set == NULL || amba_py_dict_size == NULL ||
        amba_py_dict_next == NULL || amba_py_object_str == NULL ||
        amba_py_has_attr == NULL || amba_py_type_of == NULL ||
        amba_py_getitem == NULL || amba_py_setitem == NULL ||
        amba_py_length == NULL || amba_py_richcompare == NULL ||
        amba_py_err_occurred == NULL || amba_py_err_fetch == NULL ||
        amba_py_err_normalize == NULL || amba_py_err_clear == NULL ||
        amba_py_none == NULL) {
        amba_dl_close(amba_py_lib);
        amba_py_lib = NULL;
        amba_py_state = -1;
        return;
    }
    amba_py_state = 1;
}

static void amba_py_require(void) {
    amba_py_load();
    if (amba_py_state != 1) {
        amba_throw_text(
            "jembatan Python ora kasedhiya; pasang python3 utawa setel AMBALANG_PYTHON_LIB");
    }
    if (!amba_py_is_initialized()) {
        amba_py_initialize();
    }
}

static _Noreturn void amba_py_raise(void) {
    PyObject *type = NULL;
    PyObject *value = NULL;
    PyObject *tb = NULL;
    char msg[1024];
    if (amba_py_err_occurred() != NULL && amba_py_err_fetch != NULL) {
        amba_py_err_fetch(&type, &value, &tb);
        amba_py_err_normalize(&type, &value, &tb);
    }
    msg[0] = '\0';
    if (value != NULL && amba_py_object_str != NULL) {
        PyObject *text = amba_py_object_str(value);
        const char *utf = text != NULL ? amba_py_unicode_utf8(text) : NULL;
        snprintf(msg, sizeof(msg), "%s", utf != NULL ? utf : "kesalahan Python");
        if (text != NULL && amba_py_decref != NULL) {
            amba_py_decref(text);
        }
    } else {
        snprintf(msg, sizeof(msg), "kesalahan Python");
    }
    if (type != NULL && amba_py_decref != NULL) {
        amba_py_decref(type);
    }
    if (value != NULL && amba_py_decref != NULL) {
        amba_py_decref(value);
    }
    if (tb != NULL && amba_py_decref != NULL) {
        amba_py_decref(tb);
    }
    fflush(stdout);
    amba_throw_text("python: %s", msg);
}

static PyObject *amba_py_owned(PyObject *o) {
    if (o != NULL && amba_py_incref != NULL) {
        amba_py_incref(o);
    }
    return o;
}

static AmbaValue amba_py_handle_new(PyObject *o) {
    if (amba_py_handles.len == amba_py_handles.cap) {
        size_t cap = amba_py_handles.cap == 0 ? 16 : amba_py_handles.cap * 2;
        PyObject **items =
            (PyObject **)realloc(amba_py_handles.items, cap * sizeof(PyObject *));
        if (items == NULL) {
            amba_throw_text("memori entek");
        }
        amba_py_handles.items = items;
        amba_py_handles.cap = cap;
    }
    amba_py_handles.items[amba_py_handles.len] = o;
    amba_py_handles.len++;
    AmbaValue value;
    value.kind = AMBA_PY;
    value.as.i = (long long)amba_py_handles.len;
    return value;
}

static PyObject *amba_py_handle_get(AmbaValue handle) {
    long long index = handle.as.i;
    if ((handle.kind != AMBA_PY && handle.kind != AMBA_ANGKA) || index < 1 ||
        (size_t)index > amba_py_handles.len ||
        amba_py_handles.items[index - 1] == NULL) {
        amba_throw_text("handle Python ora valid");
    }
    return amba_py_handles.items[index - 1];
}

static const char *amba_py_text(AmbaValue v, const char *what) {
    if (v.kind != AMBA_TEKS) {
        amba_throw_text("%s butuh teks", what);
    }
    return ((AmbaString *)v.as.ptr)->data;
}

static PyObject *amba_py_from_value(AmbaValue v) {
    switch (v.kind) {
        case AMBA_KOSONG:
            return amba_py_owned(amba_py_none);
        case AMBA_ANGKA:
            return amba_py_long_from(v.as.i);
        case AMBA_DESIMAL:
            return amba_py_float_from(v.as.d);
        case AMBA_LOGIKA:
            return amba_py_bool_from(v.as.b != 0);
        case AMBA_TEKS:
            return amba_py_unicode_from(((AmbaString *)v.as.ptr)->data);
        case AMBA_LARIK: {
            AmbaArray *a = (AmbaArray *)v.as.ptr;
            PyObject *list = amba_py_list_new((Py_ssize_t)a->len);
            if (list == NULL) {
                amba_py_raise();
            }
            for (size_t i = 0; i < a->len; i++) {
                PyObject *item = amba_py_from_value(a->data[i]);
                if (amba_py_list_set(list, (Py_ssize_t)i, item) != 0) {
                    amba_py_raise();
                }
            }
            return list;
        }
        case AMBA_PY:
            return amba_py_owned(amba_py_handle_get(v));
        case AMBA_OBJEK: {
            AmbaMap *m = (AmbaMap *)v.as.ptr;
            PyObject *dict = amba_py_dict_new();
            if (dict == NULL) {
                amba_py_raise();
            }
            for (size_t i = 0; i < m->len; i++) {
                PyObject *item = amba_py_from_value(m->entries[i].value);
                if (amba_py_dict_set(dict, m->entries[i].key, item) != 0) {
                    amba_py_raise();
                }
                if (amba_py_decref != NULL) {
                    amba_py_decref(item);
                }
            }
            return dict;
        }
        default:
            amba_throw_text("nilai iki ora bisa dikirim menyang Python");
    }
    return NULL;
}

static AmbaValue amba_py_to_value(PyObject *o) {
    if (o == NULL || o == amba_py_none) {
        return amba_null();
    }
    if (o == amba_py_true) {
        return amba_logika(1);
    }
    if (o == amba_py_false) {
        return amba_logika(0);
    }

    const char *utf = amba_py_unicode_utf8(o);
    if (utf != NULL && amba_py_err_occurred() == NULL) {
        return amba_text(utf);
    }
    amba_py_err_clear();

    long long n = amba_py_long_as(o);
    if (amba_py_err_occurred() == NULL) {
        return amba_int(n);
    }
    amba_py_err_clear();

    double d = amba_py_float_as(o);
    if (amba_py_err_occurred() == NULL) {
        return amba_des(d);
    }
    amba_py_err_clear();

    Py_ssize_t len = amba_py_list_size(o);
    if (amba_py_err_occurred() == NULL) {
        AmbaArray *arr = amba_arr_new();
        for (Py_ssize_t i = 0; i < len; i++) {
            PyObject *item = amba_py_list_get(o, i);
            amba_arr_push_raw(arr, amba_py_to_value(item));
        }
        return amba_larik(arr);
    }
    amba_py_err_clear();

    len = amba_py_tuple_size != NULL ? amba_py_tuple_size(o) : -1;
    if (amba_py_err_occurred() == NULL && len >= 0) {
        AmbaArray *arr = amba_arr_new();
        for (Py_ssize_t i = 0; i < len; i++) {
            PyObject *item = amba_py_tuple_get(o, i);
            amba_arr_push_raw(arr, amba_py_to_value(item));
        }
        return amba_larik(arr);
    }
    amba_py_err_clear();

    len = amba_py_dict_size(o);
    if (amba_py_err_occurred() == NULL) {
        AmbaMap *map = amba_map_new();
        Py_ssize_t pos = 0;
        PyObject *key = NULL;
        PyObject *val = NULL;
        while (amba_py_dict_next(o, &pos, &key, &val)) {
            PyObject *ks = amba_py_object_str(key);
            const char *k = ks != NULL ? amba_py_unicode_utf8(ks) : NULL;
            amba_map_set(map, k != NULL ? k : "", k != NULL ? strlen(k) : 0,
                         amba_py_to_value(val));
            if (ks != NULL && amba_py_decref != NULL) {
                amba_py_decref(ks);
            }
        }
        return amba_objek(map);
    }
    amba_py_err_clear();

    PyObject *text = amba_py_object_str(o);
    if (text == NULL) {
        amba_py_raise();
    }
    utf = amba_py_unicode_utf8(text);
    AmbaValue out = amba_text(utf != NULL ? utf : "<objek>");
    if (amba_py_decref != NULL) {
        amba_py_decref(text);
    }
    return out;
}

static PyObject *amba_py_builtin(const char *name) {
    PyObject *builtins = amba_py_import("builtins");
    if (builtins == NULL) {
        amba_py_raise();
    }
    PyObject *fn = amba_py_getattr(builtins, name);
    if (fn == NULL) {
        amba_py_raise();
    }
    if (amba_py_decref != NULL) {
        amba_py_decref(builtins);
    }
    return fn;
}

static AmbaValue amba_py_run(AmbaValue code, int want_value) {
    amba_py_require();
    PyObject *fn = amba_py_builtin(want_value ? "eval" : "exec");
    PyObject *arg = amba_py_unicode_from(amba_py_text(code, want_value ? "py_eval" : "py_eksekusi"));
    PyObject *globals = amba_py_dict_new();
    PyObject *builtins = amba_py_import("builtins");
    PyObject *tuple = amba_py_tuple_new(2);
    if (arg == NULL || globals == NULL || builtins == NULL || tuple == NULL) {
        amba_py_raise();
    }
    amba_py_dict_set(globals, "__builtins__", builtins);
    amba_py_dict_set(globals, "__name__", amba_py_unicode_from("__main__"));
    amba_py_tuple_set(tuple, 0, arg);
    amba_py_tuple_set(tuple, 1, globals);
    PyObject *res = amba_py_call(fn, tuple, NULL);
    if (amba_py_decref != NULL) {
        amba_py_decref(fn);
        amba_py_decref(tuple);
        amba_py_decref(globals);
        amba_py_decref(builtins);
    }
    if (res == NULL) {
        amba_py_raise();
    }
    fflush(stdout);
    fflush(stderr);
    if (!want_value) {
        if (amba_py_decref != NULL) {
            amba_py_decref(res);
        }
        return amba_null();
    }
    return amba_py_handle_new(res);
}

static AmbaValue amba_py_impor(AmbaValue name) {
    amba_py_require();
    PyObject *module = amba_py_import(amba_py_text(name, "py_impor"));
    if (module == NULL) {
        amba_py_raise();
    }
    return amba_py_handle_new(module);
}

static AmbaValue amba_py_eval(AmbaValue code) {
    return amba_py_run(code, 1);
}

static AmbaValue amba_py_eksekusi(AmbaValue code) {
    return amba_py_run(code, 0);
}

static AmbaValue amba_py_ambil(AmbaValue handle, AmbaValue name) {
    amba_py_require();
    PyObject *target = amba_py_handle_get(handle);
    const char *key = amba_py_text(name, "py_ambil");
    PyObject *value = amba_py_getattr(target, key);
    if (value == NULL) {
        amba_py_err_clear();
        PyObject *item = amba_py_dict_get != NULL ? amba_py_dict_get(target, key) : NULL;
        if (item == NULL) {
            amba_throw_text("python: objek ora duwe atribut utawa kunci '%s'", key);
        }
        value = amba_py_owned(item);
    }
    return amba_py_handle_new(value);
}

static AmbaValue amba_py_set(AmbaValue handle, AmbaValue name, AmbaValue value) {
    amba_py_require();
    PyObject *target = amba_py_handle_get(handle);
    const char *key = amba_py_text(name, "py_set");
    PyObject *obj = amba_py_from_value(value);
    if (amba_py_setattr(target, key, obj) != 0) {
        amba_py_err_clear();
        if (amba_py_dict_set(target, key, obj) != 0) {
            amba_py_raise();
        }
    }
    if (amba_py_decref != NULL) {
        amba_py_decref(obj);
    }
    return amba_null();
}

static AmbaValue amba_py_panggil(AmbaValue handle, AmbaValue name, AmbaValue args) {
    amba_py_require();
    PyObject *target = amba_py_handle_get(handle);
    if (args.kind != AMBA_LARIK) {
        amba_throw_text("py_panggil butuh larik argumen");
    }
    PyObject *callable = amba_py_getattr(target, amba_py_text(name, "py_panggil"));
    if (callable == NULL) {
        amba_py_raise();
    }
    AmbaArray *arr = (AmbaArray *)args.as.ptr;
    PyObject *tuple = amba_py_tuple_new((Py_ssize_t)arr->len);
    if (tuple == NULL) {
        amba_py_raise();
    }
    for (size_t i = 0; i < arr->len; i++) {
        PyObject *item = amba_py_from_value(arr->data[i]);
        if (amba_py_tuple_set(tuple, (Py_ssize_t)i, item) != 0) {
            amba_py_raise();
        }
    }
    PyObject *res = amba_py_call(callable, tuple, NULL);
    if (amba_py_decref != NULL) {
        amba_py_decref(callable);
        amba_py_decref(tuple);
    }
    if (res == NULL) {
        amba_py_raise();
    }
    fflush(stdout);
    fflush(stderr);
    return amba_py_handle_new(res);
}

static AmbaValue amba_py_ana(AmbaValue handle, AmbaValue name) {
    amba_py_require();
    int has = amba_py_has_attr(
        amba_py_handle_get(handle), amba_py_text(name, "py_ana"));
    if (has < 0) {
        amba_py_raise();
    }
    return amba_logika(has);
}

static AmbaValue amba_py_jenis(AmbaValue handle) {
    amba_py_require();
    PyObject *type = amba_py_type_of(amba_py_handle_get(handle));
    if (type == NULL) {
        amba_py_raise();
    }
    PyObject *name = amba_py_getattr(type, "__name__");
    if (name == NULL) {
        amba_py_raise();
    }
    const char *utf = amba_py_unicode_utf8(name);
    AmbaValue out = amba_text(utf != NULL ? utf : "?");
    if (amba_py_decref != NULL) {
        amba_py_decref(type);
        amba_py_decref(name);
    }
    return out;
}

static AmbaValue amba_py_panggil_kw(AmbaValue handle, AmbaValue name,
                                    AmbaValue args, AmbaValue kwargs) {
    amba_py_require();
    PyObject *target = amba_py_handle_get(handle);
    if (args.kind != AMBA_LARIK || kwargs.kind != AMBA_OBJEK) {
        amba_throw_text("py_panggil_kw butuh larik argumen lan objek kwargs");
    }
    PyObject *callable = amba_py_getattr(target, amba_py_text(name, "py_panggil_kw"));
    if (callable == NULL) {
        amba_py_raise();
    }
    AmbaArray *arr = (AmbaArray *)args.as.ptr;
    PyObject *tuple = amba_py_tuple_new((Py_ssize_t)arr->len);
    if (tuple == NULL) {
        amba_py_raise();
    }
    for (size_t i = 0; i < arr->len; i++) {
        PyObject *item = amba_py_from_value(arr->data[i]);
        if (amba_py_tuple_set(tuple, (Py_ssize_t)i, item) != 0) {
            amba_py_raise();
        }
    }
    AmbaMap *map = (AmbaMap *)kwargs.as.ptr;
    PyObject *dict = amba_py_dict_new();
    if (dict == NULL) {
        amba_py_raise();
    }
    for (size_t i = 0; i < map->len; i++) {
        PyObject *item = amba_py_from_value(map->entries[i].value);
        if (amba_py_dict_set(dict, map->entries[i].key, item) != 0) {
            amba_py_raise();
        }
        if (amba_py_decref != NULL) {
            amba_py_decref(item);
        }
    }
    PyObject *res = amba_py_call(callable, tuple, dict);
    if (amba_py_decref != NULL) {
        amba_py_decref(callable);
        amba_py_decref(tuple);
        amba_py_decref(dict);
    }
    if (res == NULL) {
        amba_py_raise();
    }
    fflush(stdout);
    fflush(stderr);
    return amba_py_handle_new(res);
}

static AmbaValue amba_py_nilai(AmbaValue handle) {
    amba_py_require();
    return amba_py_to_value(amba_py_handle_get(handle));
}

static AmbaValue amba_py_teks(AmbaValue handle) {
    amba_py_require();
    PyObject *text = amba_py_object_str(amba_py_handle_get(handle));
    if (text == NULL) {
        amba_py_raise();
    }
    const char *utf = amba_py_unicode_utf8(text);
    AmbaValue out = amba_text(utf != NULL ? utf : "");
    if (amba_py_decref != NULL) {
        amba_py_decref(text);
    }
    return out;
}

static AmbaValue amba_py_lepas(AmbaValue handle) {
    if ((handle.kind == AMBA_PY || handle.kind == AMBA_ANGKA) && handle.as.i >= 1 &&
        (size_t)handle.as.i <= amba_py_handles.len) {
        PyObject *obj = amba_py_handles.items[handle.as.i - 1];
        if (obj != NULL) {
            amba_py_handles.items[handle.as.i - 1] = NULL;
            if (amba_py_decref != NULL) {
                amba_py_decref(obj);
            }
        }
    }
    return amba_null();
}

/* ------------------------------------------------------------
 * Integrasi nilai AMBA_PY menyang runtime.
 * ------------------------------------------------------------ */

static int amba_py_is(AmbaValue v) {
    return v.kind == AMBA_PY;
}

static AmbaValue amba_py_text_value(AmbaValue v) {
    amba_py_require();
    PyObject *text = amba_py_object_str(amba_py_handle_get(v));
    if (text == NULL) {
        amba_py_raise();
    }
    const char *utf = amba_py_unicode_utf8(text);
    AmbaValue out = amba_text(utf != NULL ? utf : "");
    if (amba_py_decref != NULL) {
        amba_py_decref(text);
    }
    return out;
}

static int amba_py_truthy_value(AmbaValue v) {
    amba_py_require();
    if (amba_py_is_true == NULL) {
        return 1;
    }
    int truth = amba_py_is_true(amba_py_handle_get(v));
    if (truth < 0) {
        amba_py_raise();
    }
    return truth;
}

static AmbaValue amba_py_index_get(AmbaValue obj, AmbaValue idx) {
    amba_py_require();
    PyObject *target = amba_py_handle_get(obj);
    PyObject *key = amba_py_from_value(idx);
    PyObject *res = amba_py_getitem(target, key);
    if (amba_py_decref != NULL) {
        amba_py_decref(key);
    }
    if (res == NULL) {
        amba_py_raise();
    }
    return amba_py_handle_new(res);
}

static AmbaValue amba_py_index_set(AmbaValue obj, AmbaValue idx, AmbaValue val) {
    amba_py_require();
    PyObject *target = amba_py_handle_get(obj);
    PyObject *key = amba_py_from_value(idx);
    PyObject *value = amba_py_from_value(val);
    int status = amba_py_setitem(target, key, value);
    if (amba_py_decref != NULL) {
        amba_py_decref(key);
        amba_py_decref(value);
    }
    if (status != 0) {
        amba_py_raise();
    }
    return val;
}

static AmbaValue amba_py_field_get(AmbaValue obj, const char *name) {
    amba_py_require();
    PyObject *value = amba_py_getattr(amba_py_handle_get(obj), name);
    if (value == NULL) {
        amba_py_raise();
    }
    return amba_py_handle_new(value);
}

static AmbaValue amba_py_field_set(AmbaValue obj, const char *name, AmbaValue val) {
    amba_py_require();
    PyObject *value = amba_py_from_value(val);
    int status = amba_py_setattr(amba_py_handle_get(obj), name, value);
    if (amba_py_decref != NULL) {
        amba_py_decref(value);
    }
    if (status != 0) {
        amba_py_raise();
    }
    return val;
}

static AmbaValue amba_py_method_call(AmbaValue obj, const char *name, int argc,
                                     AmbaValue *argv) {
    amba_py_require();
    PyObject *callable = amba_py_getattr(amba_py_handle_get(obj), name);
    if (callable == NULL) {
        amba_py_raise();
    }
    PyObject *tuple = amba_py_tuple_new((Py_ssize_t)argc);
    if (tuple == NULL) {
        amba_py_raise();
    }
    for (int i = 0; i < argc; i++) {
        PyObject *item = amba_py_from_value(argv[i]);
        if (amba_py_tuple_set(tuple, (Py_ssize_t)i, item) != 0) {
            amba_py_raise();
        }
    }
    PyObject *res = amba_py_call(callable, tuple, NULL);
    if (amba_py_decref != NULL) {
        amba_py_decref(callable);
        amba_py_decref(tuple);
    }
    if (res == NULL) {
        amba_py_raise();
    }
    fflush(stdout);
    fflush(stderr);
    return amba_py_handle_new(res);
}

static AmbaValue amba_py_call_value(AmbaValue fn, int argc, AmbaValue *argv) {
    amba_py_require();
    PyObject *callable = amba_py_handle_get(fn);
    PyObject *tuple = amba_py_tuple_new((Py_ssize_t)argc);
    if (tuple == NULL) {
        amba_py_raise();
    }
    for (int i = 0; i < argc; i++) {
        PyObject *item = amba_py_from_value(argv[i]);
        if (amba_py_tuple_set(tuple, (Py_ssize_t)i, item) != 0) {
            amba_py_raise();
        }
    }
    PyObject *res = amba_py_call(callable, tuple, NULL);
    if (amba_py_decref != NULL) {
        amba_py_decref(tuple);
    }
    if (res == NULL) {
        amba_py_raise();
    }
    fflush(stdout);
    fflush(stderr);
    return amba_py_handle_new(res);
}

static long long amba_py_len(AmbaValue v) {
    amba_py_require();
    Py_ssize_t len = amba_py_length(amba_py_handle_get(v));
    if (len < 0) {
        amba_py_raise();
    }
    return (long long)len;
}

static long long amba_py_iter_len(AmbaValue v) {
    return amba_py_len(v);
}

static AmbaValue amba_py_iter_value(AmbaValue v, long long i) {
    amba_py_require();
    PyObject *key = amba_py_long_from(i);
    if (key == NULL) {
        amba_py_raise();
    }
    PyObject *res = amba_py_getitem(amba_py_handle_get(v), key);
    if (amba_py_decref != NULL) {
        amba_py_decref(key);
    }
    if (res == NULL) {
        amba_py_raise();
    }
    return amba_py_handle_new(res);
}

static AmbaValue amba_py_ukur(AmbaValue v) {
    return amba_int(amba_py_len(v));
}

static AmbaValue amba_py_repr(AmbaValue v) {
    amba_py_require();
    PyObject *text = amba_py_object_repr(amba_py_handle_get(v));
    if (text == NULL) {
        amba_py_raise();
    }
    const char *utf = amba_py_unicode_utf8(text);
    AmbaValue out = amba_text(utf != NULL ? utf : "");
    if (amba_py_decref != NULL) {
        amba_py_decref(text);
    }
    return out;
}

static AmbaValue amba_py_dir(AmbaValue v) {
    amba_py_require();
    PyObject *fn = amba_py_builtin("dir");
    PyObject *tuple = amba_py_tuple_new(1);
    if (tuple == NULL) {
        amba_py_raise();
    }
    PyObject *arg = amba_py_owned(amba_py_handle_get(v));
    if (amba_py_tuple_set(tuple, 0, arg) != 0) {
        amba_py_raise();
    }
    PyObject *res = amba_py_call(fn, tuple, NULL);
    if (amba_py_decref != NULL) {
        amba_py_decref(fn);
        amba_py_decref(tuple);
    }
    if (res == NULL) {
        amba_py_raise();
    }
    AmbaValue out = amba_py_to_value(res);
    if (amba_py_decref != NULL) {
        amba_py_decref(res);
    }
    return out;
}

static int amba_py_equal(AmbaValue a, AmbaValue b, int *handled) {
    if (a.kind != AMBA_PY && b.kind != AMBA_PY) {
        *handled = 0;
        return 0;
    }
    *handled = 1;
    amba_py_require();
    PyObject *pa = amba_py_from_value(a);
    PyObject *pb = amba_py_from_value(b);
    int eq = amba_py_richcompare(pa, pb, 2);
    if (amba_py_decref != NULL) {
        amba_py_decref(pa);
        amba_py_decref(pb);
    }
    if (eq < 0) {
        amba_py_raise();
    }
    return eq;
}
