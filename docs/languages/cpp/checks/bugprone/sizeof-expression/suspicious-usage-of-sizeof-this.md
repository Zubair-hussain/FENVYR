# bugprone-sizeof-expression: Suspicious usage of 'sizeof(this)'

The `this` keyword is evaluated to a pointer to an object of a given type.
The expression `sizeof(this)` is returning the size of a pointer. The
programmer most likely wanted the size of the object and not the size of the
pointer.

```c++
class Point {
  [...]
  size_t size() { return sizeof(this); }  // should probably be sizeof(*this)
  [...]
};
```

---
Source: clang-tidy by the LLVM project, https://clang.llvm.org/extra/clang-tidy/checks/bugprone/sizeof-expression.html. Licence: Apache-2.0 with LLVM exceptions.
