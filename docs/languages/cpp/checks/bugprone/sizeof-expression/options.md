# bugprone-sizeof-expression: Options

**`WarnOnSizeOfConstant`**

When `true`, the check will warn on an expression like
`sizeof(CONSTANT)`. Default is `true`.

**`WarnOnSizeOfIntegerExpression`**

When `true`, the check will warn on an expression like `sizeof(expr)`
where the expression results in an integer. Default is `false`.

**`WarnOnSizeOfThis`**

When `true`, the check will warn on an expression like `sizeof(this)`.
Default is `true`.

**`WarnOnSizeOfCompareToConstant`**

When `true`, the check will warn on an expression like
`sizeof(expr) <= k` for a suspicious constant `k` while `k` is `0` or
greater than `0x8000`. Default is `true`.

**`WarnOnSizeOfPointerToAggregate`**

When `true`, the check will warn when the argument of `sizeof` is either a
pointer-to-aggregate type, an expression returning a pointer-to-aggregate
value or an expression that returns a pointer from an array-to-pointer
conversion (that may be implicit or explicit, for example `array + 2` or
`(int *)array`). Default is `true`.

**`WarnOnSizeOfPointer`**

When `true`, the check will report all expressions where the argument of
`sizeof` is an expression that produces a pointer (except for a few
idiomatic expressions that are probably intentional and correct).
This detects occurrences of CWE 467. Default is `false`.

**`WarnOnOffsetDividedBySizeOf`**

When `true`, the check will warn on pointer arithmetic where the
element count is obtained from a division with `sizeof(...)`,
e.g., `Ptr + Bytes / sizeof(*T)`. Default is `true`.

**`WarnOnSizeOfInLoopTermination`**

When `true`, the check will warn about incorrect use of sizeof expression
in loop termination condition. The warning triggers if the `sizeof`
expression appears to be incorrectly used to determine the number of
array/buffer elements.
e.g, `long arr[10]; for(int i = 0; i < sizeof(arr); i++) { ... }`. Default
is `true`.

---
Source: clang-tidy by the LLVM project, https://clang.llvm.org/extra/clang-tidy/checks/bugprone/sizeof-expression.html. Licence: Apache-2.0 with LLVM exceptions.
