// Blood v0.0.23 compiles external C packages with GNU inline assembly disabled.
// Ask Clang to write the same ELF dependent-library records directly. Blood
// still checks the dependency file and the exact libraries in ui/package.blood.
#pragma once
#if defined(__linux__) && defined(__clang__) && __has_include("ui_linux.h")
#ifndef _POSIX_C_SOURCE
#define _POSIX_C_SOURCE 200809L
#endif
#include "ui_linux.h"
#undef UI_LINUX_DEP_LIB
#define BLOOD_HERO_PRAGMA_CONTENT(x) _Pragma(#x)
#define UI_LINUX_DEP_LIB(name) BLOOD_HERO_PRAGMA_CONTENT(comment(lib, name))
#endif
