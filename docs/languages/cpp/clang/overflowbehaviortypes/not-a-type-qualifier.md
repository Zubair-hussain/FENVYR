# OverflowBehaviorTypes: Not a Type Qualifier

An overflow behavior type is a *type specifier*, like `_BitInt(N)`, and not a
type qualifier like `const`, `volatile`, or `_Atomic`. `__ob_trap int` is a
distinct type from `int`, not a restricted way of accessing one.

This distinction is observable:

- `__typeof_unqual__` strips `const` and `volatile` from an overflow behavior
  type, but keeps the overflow behavior itself.

  ```c
  __typeof_unqual__(const __ob_trap int) x; // x has type '__ob_trap int'
  ```

  Stripping the overflow behavior here would silently discard a hardening
  contract, and because the user asked for the unqualified type there would be
  no opportunity to diagnose it. To deliberately discard overflow behavior,
  cast to the underlying type.

- An overflow behavior type does not match its underlying type in a `_Generic`
  association or a C++ template specialization, as described in the
  "C \_Generic Expressions" and "C++ Template Specializations" sections below.

Qualifiers may still be applied to an overflow behavior type, and they behave
as they do on any other type:

```c
const __ob_trap int a = 0;
a = 1; // error: cannot assign to variable 'a' with const-qualified type
       // '__ob_trap const int'
```

---
Source: Clang documentation by the LLVM project, https://clang.llvm.org/docs/OverflowBehaviorTypes.html. Licence: Apache-2.0 with LLVM exceptions.
