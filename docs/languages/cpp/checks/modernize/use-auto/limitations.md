# modernize-use-auto: Limitations

- If the initializer is an explicit conversion constructor, the check will not
  replace the type specifier even though it would be safe to do so.
- User-defined iterators are not handled at this time.

---
Source: clang-tidy by the LLVM project, https://clang.llvm.org/extra/clang-tidy/checks/modernize/use-auto.html. Licence: Apache-2.0 with LLVM exceptions.
