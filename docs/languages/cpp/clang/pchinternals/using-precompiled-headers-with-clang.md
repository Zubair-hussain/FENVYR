# Precompiled Header and Modules Internals: Using Precompiled Headers with clang

The Clang compiler frontend, `clang -cc1`, supports two command line options
for generating and using PCH files.

To generate PCH files using `clang -cc1`, use the option `-emit-pch`:

```bash
$ clang -cc1 test.h -emit-pch -o test.h.pch
```

This option is transparently used by `clang` when generating PCH files. The
resulting PCH file contains the serialized form of the compiler's internal
representation after it has completed parsing and semantic analysis. The PCH
file can then be used as a prefix header with the `-include-pch`
option:

```bash
$ clang -cc1 -include-pch test.h.pch test.c -o test.s
```

---
Source: Clang documentation by the LLVM project, https://clang.llvm.org/docs/PCHInternals.html. Licence: Apache-2.0 with LLVM exceptions.
