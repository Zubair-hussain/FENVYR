# UndefinedBehaviorSanitizer: Issue Suppression

UndefinedBehaviorSanitizer is not expected to produce false positives.
If you see one, look again; most likely it is a true positive!

### Disabling Instrumentation with `__attribute__((no_sanitize("undefined")))`

You disable UBSan checks for particular functions with
`__attribute__((no_sanitize("undefined")))`. You can use all values of
`-fsanitize=` flag in this attribute, e.g. if your function deliberately
contains possible signed integer overflow, you can use
`__attribute__((no_sanitize("signed-integer-overflow")))`.

This attribute may not be
supported by other compilers, so consider using it together with
`#if defined(__clang__)`.

### Interaction of Inlining with Disabling Sanitizer Instrumentation

Unlike many of the other sanitizers (e.g., ASan/MSan, TSan), UBSan is largely
compatible with inlining, both the compiler's heuristic inlining as well as
`__attribute__((always_inline))`.

There are (at least) two exceptions:

- inlining may change the layout of variables, which can affect whether
  the `alignment` check detects an under-aligned variable
- combining `__attribute((no_sanitize("local-bounds")))` with
  `__attribute((always_inline))` is not supported

### Disabling Overflow Instrumentation with `__attribute__((overflow_behavior(wrap)))`

For more fine-grained control over how integer overflow is handled, you can use
the `__attribute__((overflow_behavior(wrap)))` attribute. This attribute can
be applied to `typedef` declarations and integer types to specify that
arithmetic operations on that type should wrap on overflow. This can be used to
disable overflow sanitization for specific types, while leaving it enabled for
all other types.

The `overflow_behavior` attribute not only affects UBSan instrumentation
but also changes the fundamental overflow behavior of arithmetic operations
on the annotated type. Operations on types marked with `wrap` will have
well-defined wrapping semantics, while operations on types marked with
`trap` will be checked for overflow (regardless of global flags like
`-fwrapv`).

The attribute also affects implicit type promotion rules: when an overflow
behavior type participates in arithmetic operations with standard integer
types, the result maintains the overflow behavior type's characteristics,
including its bit-width. This means annotated types can preserve narrower
widths that would normally be promoted, allowing operations to stay within
the constraints of the smallest annotated type in the expression.

For more information, see `OverflowBehaviorTypes`.

### Enforcing Overflow Instrumentation with `__attribute__((overflow_behavior(trap)))`

Conversely, you can use `__attribute__((overflow_behavior(trap)))` to
enforce overflow checks for a specific type, even when `-fwrapv` is enabled
globally. This is useful for ensuring that critical calculations are always
checked for overflow, regardless of the global compiler settings.

For more information, see `OverflowBehaviorTypes`.

### Suppressing Errors in Recompiled Code (Ignorelist)

UndefinedBehaviorSanitizer supports `src` and `fun` entity types in
`SanitizerSpecialCaseList`, that can be used to suppress error reports
in the specified source files or functions.

### Runtime suppressions

Sometimes you can suppress UBSan error reports for specific files, functions,
or libraries without recompiling the code. You need to pass a path to
suppression file in a `UBSAN_OPTIONS` environment variable.

```bash
UBSAN_OPTIONS=suppressions=MyUBSan.supp
```

Alternatively, you can provide default suppressions by defining a
`__ubsan_default_suppressions` function:

```c++
extern "C" const char *__ubsan_default_suppressions() {
  return "signed-integer-overflow:file-with-known-overflow.cpp\n"
         "alignment:function_doing_unaligned_access\n";
}
```

You need to specify a `check` you are suppressing and the
bug location. For example:

```bash
signed-integer-overflow:file-with-known-overflow.cpp
alignment:function_doing_unaligned_access
vptr:shared_object_with_vptr_failures.so
```

There are several limitations:

- Sometimes your binary must have enough debug info and/or symbol table, so
  that the runtime could figure out source file or function name to match
  against the suppression.
- It is only possible to suppress recoverable checks. For the example above,
  you can additionally pass
  `-fsanitize-recover=signed-integer-overflow,alignment,vptr`, although
  most of UBSan checks are recoverable by default.
- Check groups (like `undefined`) can't be used in suppressions file, only
  fine-grained checks are supported.

---
Source: Clang documentation by the LLVM project, https://clang.llvm.org/docs/UndefinedBehaviorSanitizer.html. Licence: Apache-2.0 with LLVM exceptions.
