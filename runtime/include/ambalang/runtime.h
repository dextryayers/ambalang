#ifndef AMBALANG_RUNTIME_H
#define AMBALANG_RUNTIME_H

#define _GNU_SOURCE
#include <ctype.h>
#include <errno.h>
#include <math.h>
#include <pthread.h>
#include <setjmp.h>
#include <stdarg.h>
#include <stdint.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include <sys/stat.h>
#ifndef _WIN32
#include <sys/wait.h>
#endif
#include <time.h>

#include "ambalang/platform.h"
#include "ambalang/value.h"
#include "ambalang/function.h"
#include "ambalang/string.h"
#include "ambalang/array.h"
#include "ambalang/memory.h"
#include "ambalang/async.h"
#include "ambalang/object.h"
#include "ambalang/error.h"
#include "ambalang/python.h"

#endif /* AMBALANG_RUNTIME_H */
