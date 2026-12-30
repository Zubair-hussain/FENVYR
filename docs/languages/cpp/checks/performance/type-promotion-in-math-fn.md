# performance-type-promotion-in-math-fn

Finds calls to C math library functions (from `math.h` or, in C++, `cmath`)
with implicit `float` to `double` promotions.

For example, warns on `::sin(0.f)`, because this function's parameter is a
double. You probably meant to call `std::sin(0.f)` (in C++), or `sinf(0.f)`
(in C).

```cpp
float a;
asin(a);

// becomes

float a;
std::asin(a);
```

---
Source: clang-tidy by the LLVM project, https://clang.llvm.org/extra/clang-tidy/checks/performance/type-promotion-in-math-fn.html. Licence: Apache-2.0 with LLVM exceptions.
