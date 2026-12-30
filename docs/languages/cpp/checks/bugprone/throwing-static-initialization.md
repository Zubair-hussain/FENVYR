# bugprone-throwing-static-initialization

Finds all `static` or `thread_local` variable declarations where the
initializer for the object may throw an exception.

## Options

**`AllowedTypes`**

  A semicolon-separated list of names of types that will be excluded from
  this check (declarations with matching type will be excluded). Regular
  expressions are accepted, e.g. `[Rr]ef(erence)?$` matches every type with
  suffix `Ref`, `ref`, `Reference` and `reference`. If a name in the
  list contains the sequence `::`, it is matched against the qualified type
  name (i.e. `namespace::Type`), otherwise it is matched against only the
  type name (i.e. `Type`). Default is an empty string.

## References

This check corresponds to the CERT C++ Coding Standard rule
[ERR58-CPP. Handle all exceptions thrown before main() begins executing](https://cmu-sei.github.io/secure-coding-standards/sei-cert-cpp-coding-standard/rules/exceptions-and-error-handling-err/err58-cpp/).

---
Source: clang-tidy by the LLVM project, https://clang.llvm.org/extra/clang-tidy/checks/bugprone/throwing-static-initialization.html. Licence: Apache-2.0 with LLVM exceptions.
