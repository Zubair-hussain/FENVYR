# MemorySanitizer: Limitations

- MemorySanitizer uses 2x more real memory than a native run, 3x with
  origin tracking.
- MemorySanitizer maps (but not reserves) 64 Terabytes of virtual
  address space. This means that tools like `ulimit` may not work as
  usually expected.
- Static linking is not supported.
- Older versions of MSan (LLVM 3.7 and older) didn't work with
  non-position-independent executables, and could fail on some Linux
  kernel versions with disabled ASLR. Refer to documentation for older versions
  for more details.
- MemorySanitizer might be incompatible with position-independent executables
  from FreeBSD 13 but there is a check done at runtime and throws a warning
  in this case.

---
Source: Clang documentation by the LLVM project, https://clang.llvm.org/docs/MemorySanitizer.html. Licence: Apache-2.0 with LLVM exceptions.
