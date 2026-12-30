# Clang Language Extensions: Extensions to specify floating-point flags

The `#pragma clang fp` pragma allows floating-point options to be specified
for a section of the source code. This pragma can only appear at file scope or
at the start of a compound statement (excluding comments). When using within a
compound statement, the pragma is active within the scope of the compound
statement.

Currently, the following settings can be controlled with this pragma:

`#pragma clang fp reassociate` allows control over the reassociation
of floating point expressions. When enabled, this pragma allows the expression
`x + (y + z)` to be reassociated as `(x + y) + z`.
Reassociation can also occur across multiple statements.
This pragma can be used to disable reassociation when it is otherwise
enabled for the translation unit with the `-fassociative-math` flag.
The pragma can take two values: `on` and `off`.

```c++
float f(float x, float y, float z)
{
  // Enable floating point reassociation across statements
  #pragma clang fp reassociate(on)
  float t = x + y;
  float v = t + z;
}
```

`#pragma clang fp reciprocal` allows control over using reciprocal
approximations in floating point expressions. When enabled, this
pragma allows the expression `x / y` to be approximated as `x *
(1.0 / y)`. This pragma can be used to disable reciprocal
approximation when it is otherwise enabled for the translation unit
with the `-freciprocal-math` flag or other fast-math options. The
pragma can take two values: `on` and `off`.

```c++
float f(float x, float y)
{
  // Enable floating point reciprocal approximation
  #pragma clang fp reciprocal(on)
  return x / y;
}
```

`#pragma clang fp contract` specifies whether the compiler should
contract a multiply and an addition (or subtraction) into a fused FMA
operation when supported by the target.

The pragma can take three values: `on`, `fast` and `off`. The `on`
option is identical to using `#pragma STDC FP_CONTRACT(ON)` and it allows
fusion as specified the language standard. The `fast` option allows fusion
in cases when the language standard does not make this possible (e.g., across
statements in C).

```c++
for(...) {
  #pragma clang fp contract(fast)
  a = b[i] * c[i];
  d[i] += a;
}
```

The pragma can also be used with `off` which turns FP contraction off for a
section of the code. This can be useful when fast contraction is otherwise
enabled for the translation unit with the `-ffp-contract=fast-honor-pragmas` flag.
Note that `-ffp-contract=fast` will override pragmas to fuse multiply and
addition across statements regardless of any controlling pragmas.

`#pragma clang fp exceptions` specifies floating point exception behavior. It
may take one of the values: `ignore`, `maytrap` or `strict`. Meaning of
these values is same as for [constrained floating point intrinsics](http://llvm.org/docs/LangRef.html#constrained-floating-point-intrinsics).

```c++
{
  // Preserve floating point exceptions
  #pragma clang fp exceptions(strict)
  z = x + y;
  if (fetestexcept(FE_OVERFLOW))
    ...
}
```

A `#pragma clang fp` pragma may contain any number of options:

```c++
void func(float *dest, float a, float b) {
  #pragma clang fp exceptions(maytrap) contract(fast) reassociate(on)
  ...
}
```

`#pragma clang fp eval_method` allows floating-point behavior to be specified
for a section of the source code. This pragma can appear at file or namespace
scope, or at the start of a compound statement (excluding comments).
The pragma is active within the scope of the compound statement.

When `pragma clang fp eval_method(source)` is enabled, the section of code
governed by the pragma behaves as though the command-line option
`-ffp-eval-method=source` is enabled. Rounds intermediate results to
source-defined precision.

When `pragma clang fp eval_method(double)` is enabled, the section of code
governed by the pragma behaves as though the command-line option
`-ffp-eval-method=double` is enabled. Rounds intermediate results to
`double` precision.

When `pragma clang fp eval_method(extended)` is enabled, the section of code
governed by the pragma behaves as though the command-line option
`-ffp-eval-method=extended` is enabled. Rounds intermediate results to
target-dependent `long double` precision. In Win32 programming, for instance,
the long double data type maps to the double, 64-bit precision data type.

The full syntax this pragma supports is
`#pragma clang fp eval_method(source|double|extended)`.

```c++
for(...) {
  // The compiler will use long double as the floating-point evaluation
  // method.
  #pragma clang fp eval_method(extended)
  a = b[i] * c[i] + e;
}
```

Note: `math.h` defines the typedefs `float_t` and `double_t` based on the active
evaluation method at the point where the header is included, not where the
typedefs are used. Because of this, it is unwise to combine these typedefs with
`#pragma clang fp eval_method`. To catch obvious bugs, Clang will emit an
error for any references to these typedefs within the scope of this pragma;
however, this is not a fool-proof protection, and programmers must take care.

`#pragma clang fp accuracy` sets the maximum error, in units in the last place
(ULP), allowed for the floating-point operations it governs. The argument is a
non-negative integer or floating-point literal, or `default`, and may come from
a macro expansion. The value replaces the language default, so it can
either relax or tighten it. The compiler may always compute a more accurate
result. The accuracy is emitted in LLVM IR as
[`!fpmath` metadata](https://llvm.org/docs/LangRef.html#fpmath-metadata).

```c++
float rcp(float x) {
  // Allow 1/x to be computed with up to 2.5 ULP of error.
  #pragma clang fp accuracy(2.5)
  return 1.0f / x;
}
```

The pragma applies to:

* floating-point division (`/` and `/=`) on scalar, vector and matrix types,
  and on a complex dividend with a real divisor;
* square root computed by `sqrt`, `sqrtf`, `sqrtl`, the `__builtin_sqrt`
  family and `__builtin_elementwise_sqrt`, when these are emitted as the
  `llvm.sqrt` intrinsic rather than as a library call;
* calls to the OpenCL `sqrt` built-in functions, and to `sqrt` in CUDA and HIP
  device code, unless `-fno-builtin` is used.

Other operations, including complex division with a complex divisor and other
math library functions, are not affected. When an operation is evaluated in a
wider type, for example because of `_Float16` excess precision or
`#pragma clang fp eval_method`, the bound applies to the operation in the wider
type.

`accuracy(0)` requests the correctly rounded result, and emits no `!fpmath`
metadata. It overrides the relaxed division and square root of OpenCL without
`-cl-fp32-correctly-rounded-divide-sqrt`, and of HIP device code with
`-fno-hip-fp32-correctly-rounded-divide-sqrt`. It does not turn off other
options that allow approximation, such as `#pragma clang fp reciprocal(on)` or
`-ffast-math`, and it does not change how a library function such as OpenCL
`sqrt` is implemented. `accuracy(default)` restores the accuracy given by the
language and command-line options.

`#pragma float_control(precise, on)` and the `optnone` attribute disable
options such as `reassociate` and `reciprocal`, but they do not reset the
accuracy.

The value is stored with a 3-bit significand, so it is rounded down to the
nearest representable value, which is a stricter bound. Representable values
range from 0.5 to 20480 ULP; for example 0.5, 1, 1.5, 2.5, 3 and 16 are exact.
Values smaller than 0.5 are treated as 0 and values larger than 20480 as 20480.

Older compilers reject unknown `#pragma clang fp` options. Use
`__has_extension(pragma_clang_fp_accuracy)` to test for support.

The `#pragma float_control` pragma allows precise floating-point
semantics and floating-point exception behavior to be specified
for a section of the source code. This pragma can only appear at file or
namespace scope, within a language linkage specification or at the start of a
compound statement (excluding comments). When used within a compound statement,
the pragma is active within the scope of the compound statement. This pragma
is modeled after a Microsoft pragma with the same spelling and syntax. For
pragmas specified at file or namespace scope, or within a language linkage
specification, a stack is supported so that the `pragma float_control`
settings can be pushed or popped.

When `pragma float_control(precise, on)` is enabled, the section of code
governed by the pragma uses precise floating point semantics, effectively
`-ffast-math` is disabled and `-ffp-contract=on`
(fused multiply add) is enabled. This pragma enables `-fmath-errno`.

When `pragma float_control(precise, off)` is enabled, unsafe-floating point
optimizations are enabled in the section of code governed by the pragma.
Effectively `-ffast-math` is enabled and `-ffp-contract=fast`. This pragma
disables `-fmath-errno`.

When `pragma float_control(except, on)` is enabled, the section of code
governed by the pragma behaves as though the command-line option
`-ffp-exception-behavior=strict` is enabled,
when `pragma float_control(except, off)` is enabled, the section of code
governed by the pragma behaves as though the command-line option
`-ffp-exception-behavior=ignore` is enabled.

The full syntax this pragma supports is
`float_control(except|precise, on|off [, push])` and
`float_control(push|pop)`.
The `push` and `pop` forms, including using `push` as the optional
third argument, can only occur at file scope.

```c++
for(...) {
  // This block will be compiled with -fno-fast-math and -ffp-contract=on
  #pragma float_control(precise, on)
  a = b[i] * c[i] + e;
}
```

---
Source: Clang documentation by the LLVM project, https://clang.llvm.org/docs/LanguageExtensions.html. Licence: Apache-2.0 with LLVM exceptions.
