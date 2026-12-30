# readability-redundant-function-ptr-dereference

Finds redundant dereferences of a function pointer.

Before:

```cpp
int f(int,int);
int (*p)(int, int) = &f;

int i = (**p)(10, 50);
```

After:

```cpp
int f(int,int);
int (*p)(int, int) = &f;

int i = (*p)(10, 50);
```

---
Source: clang-tidy by the LLVM project, https://clang.llvm.org/extra/clang-tidy/checks/readability/redundant-function-ptr-dereference.html. Licence: Apache-2.0 with LLVM exceptions.
