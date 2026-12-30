# bugprone-virtual-near-miss

Warn if a function is a near miss (i.e. the name is very similar and
the function signature is the same) to a virtual function from a base
class.

Example:

```cpp
struct Base {
  virtual void func();
};

struct Derived : Base {
  virtual void funk();
  // warning: 'Derived::funk' has a similar name and the same signature as virtual method 'Base::func'; did you mean to override it?
};
```

---
Source: clang-tidy by the LLVM project, https://clang.llvm.org/extra/clang-tidy/checks/bugprone/virtual-near-miss.html. Licence: Apache-2.0 with LLVM exceptions.
