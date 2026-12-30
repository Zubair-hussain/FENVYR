# Clang Language Extensions: Qualified function types in C

Declaring a function with a qualified type in C is undefined behavior (C23 and
earlier) or implementation-defined behavior (C2y). Clang allows a function type
to be specified with the `const` and `volatile` qualifiers, but ignores the
qualifications.

```c
typedef int f(void);
const volatile f func; // Qualifier on function type has no effect.
```

Note, Clang does not allow an `_Atomic` function type because
of explicit constraints against atomically qualified (arrays and) function
types.

---
Source: Clang documentation by the LLVM project, https://clang.llvm.org/docs/LanguageExtensions.html. Licence: Apache-2.0 with LLVM exceptions.
