# HIP Support: C++17 Class Template Argument Deduction (CTAD) Support

Clang supports C++17 Class Template Argument Deduction (CTAD) in both host and
device code for HIP. This allows you to omit template arguments when creating
class template instances, letting the compiler deduce them from constructor
arguments.

```c++
#include <tuple>

__host__ __device__ void func() {
  std::tuple<int, int> t = std::tuple(1, 1);
}
```

In the above example, `std::tuple(1, 1)` automatically deduces the type to be
`std::tuple<int, int>`.

### Deduction Guides

User-defined deduction guides are also supported. Since deduction guides are not
executable code and only participate in type deduction, they semantically behave
as `__host__ __device__`. This ensures they are available for deduction in both
host and device contexts, and CTAD continues to respect any constraints on the
corresponding constructors in the usual C++ way.

```c++
template <typename T>
struct MyType {
  T value;
  __device__ MyType(T v) : value(v) {}
};

MyType(float) -> MyType<double>;

__device__ void deviceFunc() {
  MyType m(1.0f); // Deduces MyType<double>
}
```

**Note:** Explicit HIP target attributes such as `__host__` or `__device__`
are currently only permitted on deduction guides when both are present
(`__host__ __device__`). This usage is deprecated and will be rejected
in a future version of Clang; prefer omitting HIP target attributes on
deduction guides entirely. Clang treats all deduction guides as if they
were `__host__ __device__`, so `__host__`-only, `__device__`-only,
or `__global__` deduction guides are rejected as ill-formed.

---
Source: Clang documentation by the LLVM project, https://clang.llvm.org/docs/HIPSupport.html. Licence: Apache-2.0 with LLVM exceptions.
