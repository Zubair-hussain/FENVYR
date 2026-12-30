# readability-avoid-const-params-in-decls

Checks whether a function declaration has parameters that are top level
`const`.

`const` values in declarations do not affect the signature of a function, so
they should not be put there.

Examples:

```cpp
void f(const string);   // Bad: const is top level.
void f(const string&);  // Good: const is not top level.
```

## Options

**`IgnoreMacros`**

If set to `true`, the check will not give warnings inside macros. Default
is `true`.

---
Source: clang-tidy by the LLVM project, https://clang.llvm.org/extra/clang-tidy/checks/readability/avoid-const-params-in-decls.html. Licence: Apache-2.0 with LLVM exceptions.
