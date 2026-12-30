# Control Flow Integrity: Available schemes

Available schemes are:

- `-fsanitize=cfi-cast-strict`: Enables `strict cast checks`.
- `-fsanitize=cfi-derived-cast`: Base-to-derived cast to the wrong
  dynamic type.
- `-fsanitize=cfi-unrelated-cast`: Cast from `void*` or another
  unrelated type to the wrong dynamic type.
- `-fsanitize=cfi-nvcall`: Non-virtual call via an object whose vptr is of
  the wrong dynamic type.
- `-fsanitize=cfi-vcall`: Virtual call via an object whose vptr is of the
  wrong dynamic type.
- `-fsanitize=cfi-icall`: Indirect call of a function with wrong dynamic
  type.
- `-fsanitize=cfi-mfcall`: Indirect call via a member function pointer with
  wrong dynamic type.

You can use `-fsanitize=cfi` to enable all the schemes and use
`-fno-sanitize` flag to narrow down the set of schemes as desired.
For example, you can build your program with
`-fsanitize=cfi -fno-sanitize=cfi-nvcall,cfi-icall`
to use all schemes except for non-virtual member function call and indirect call
checking.

Remember that you have to provide `-flto` or `-flto=thin` if at
least one CFI scheme is enabled.

---
Source: Clang documentation by the LLVM project, https://clang.llvm.org/docs/ControlFlowIntegrity.html. Licence: Apache-2.0 with LLVM exceptions.
