# bugprone-sizeof-expression: Suspicious usage of 'sizeof(sizeof(...))'

Getting the `sizeof` of a `sizeof` makes no sense and is typically an error
hidden through macros.

```c++
#define INT_SZ sizeof(int)
int buf[] = { 42 };
void getInt(int* dst) {
  memcpy(dst, buf, sizeof(INT_SZ));  // sizeof(sizeof(int)) is suspicious.
}
```

---
Source: clang-tidy by the LLVM project, https://clang.llvm.org/extra/clang-tidy/checks/bugprone/sizeof-expression.html. Licence: Apache-2.0 with LLVM exceptions.
