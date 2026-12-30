# bugprone-sizeof-expression: Suspicious usage of 'sizeof(expr)'

In cases, where there is an enum or integer to represent a type, a common
mistake is to query the `sizeof` on the integer or enum that represents the
type that should be used by `sizeof`. This results in the size of the integer
and not of the type the integer represents:

```c++
enum data_type {
  FLOAT_TYPE,
  DOUBLE_TYPE
};

struct data {
  data_type type;
  void* buffer;
  data_type get_type() {
    return type;
  }
};

void f(data d, int numElements) {
  // should be sizeof(float) or sizeof(double), depending on d.get_type()
  int numBytes = numElements * sizeof(d.get_type());
  ...
}
```

---
Source: clang-tidy by the LLVM project, https://clang.llvm.org/extra/clang-tidy/checks/bugprone/sizeof-expression.html. Licence: Apache-2.0 with LLVM exceptions.
