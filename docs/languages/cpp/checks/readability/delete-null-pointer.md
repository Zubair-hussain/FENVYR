# readability-delete-null-pointer

Checks the `if` statements where a pointer's existence is checked and
then deletes the pointer.
The check is unnecessary as deleting a null pointer has no effect.

```cpp
int *p;
if (p)
  delete p;
```

---
Source: clang-tidy by the LLVM project, https://clang.llvm.org/extra/clang-tidy/checks/readability/delete-null-pointer.html. Licence: Apache-2.0 with LLVM exceptions.
