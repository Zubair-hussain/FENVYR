# Clang Language Extensions: Initializer lists for complex numbers in C

clang supports an extension which allows the following in C:

```c++
#include <math.h>
#include <complex.h>
complex float x = { 1.0f, INFINITY }; // Init to (1, Inf)
```

This construct is useful because there is no way to separately initialize the
real and imaginary parts of a complex variable in standard C, given that clang
does not support `_Imaginary`. (Clang also supports the `__real__` and
`__imag__` extensions from gcc, which help in some cases, but are not usable
in static initializers.)

Note that this extension does not allow eliding the braces; the meaning of the
following two lines is different:

```c++
complex float x[] = { { 1.0f, 1.0f } }; // [0] = (1, 1)
complex float x[] = { 1.0f, 1.0f }; // [0] = (1, 0), [1] = (1, 0)
```

This extension also works in C++ mode, as far as that goes, but does not apply
to the C++ `std::complex`. (In C++11, list initialization allows the same
syntax to be used with `std::complex` with the same meaning.)

For GCC compatibility, `__builtin_complex(re, im)` can also be used to
construct a complex number from the given real and imaginary components.

---
Source: Clang documentation by the LLVM project, https://clang.llvm.org/docs/LanguageExtensions.html. Licence: Apache-2.0 with LLVM exceptions.
