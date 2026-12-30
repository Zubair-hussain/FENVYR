# bugprone-sizeof-expression: Suspicious usage of 'sizeof(K)'

A common mistake is to query the `sizeof` of an integer literal. This is
equivalent to query the size of its type (probably `int`). The intent of the
programmer was probably to simply get the integer and not its size.

```c++
#define BUFLEN 42
char buf[BUFLEN];
memset(buf, 0, sizeof(BUFLEN));  // sizeof(42) ==> sizeof(int)
```

---
Source: clang-tidy by the LLVM project, https://clang.llvm.org/extra/clang-tidy/checks/bugprone/sizeof-expression.html. Licence: Apache-2.0 with LLVM exceptions.
