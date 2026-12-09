#ifndef AMBALANG_PYTHON_H
#define AMBALANG_PYTHON_H

#include "ambalang/value.h"

/*
 * Jembatan Python. Kabeh fungsi iki mung nggunakake CPython nalika nilai
 * kasebut AMBA_PY; jembatan dimuat kanthi malas liwat dlopen.
 */

static int amba_py_is(AmbaValue v);
static AmbaValue amba_py_text_value(AmbaValue v);
static int amba_py_truthy_value(AmbaValue v);
static AmbaValue amba_py_index_get(AmbaValue obj, AmbaValue idx);
static AmbaValue amba_py_index_set(AmbaValue obj, AmbaValue idx, AmbaValue val);
static AmbaValue amba_py_field_get(AmbaValue obj, const char *name);
static AmbaValue amba_py_field_set(AmbaValue obj, const char *name, AmbaValue val);
static AmbaValue amba_py_method_call(AmbaValue obj, const char *name, int argc,
                                     AmbaValue *argv);
static AmbaValue amba_py_call_value(AmbaValue fn, int argc, AmbaValue *argv);
static AmbaValue amba_py_panggil_kw(AmbaValue handle, AmbaValue name,
                                    AmbaValue args, AmbaValue kwargs);
static long long amba_py_len(AmbaValue v);
static long long amba_py_iter_len(AmbaValue v);
static AmbaValue amba_py_iter_value(AmbaValue v, long long i);
static int amba_py_equal(AmbaValue a, AmbaValue b, int *handled);

#endif /* AMBALANG_PYTHON_H */
