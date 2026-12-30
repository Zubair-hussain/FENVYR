# bugprone-sizeof-expression: Suspicious usage of 'sizeof(char\*)'

There is a subtle difference between declaring a string literal with
`char* A = ""` and `char A[] = ""`. The first case has the type `char*`
instead of the aggregate type `char[]`. Using `sizeof` on an object
declared with `char*` type is returning the size of a pointer instead of
the number of characters (bytes) in the string literal.

```c++
const char* kMessage = "Hello World!";      // const char kMessage[] = "...";
void getMessage(char* buf) {
  memcpy(buf, kMessage, sizeof(kMessage));  // sizeof(char*)
}
```

---
Source: clang-tidy by the LLVM project, https://clang.llvm.org/extra/clang-tidy/checks/bugprone/sizeof-expression.html. Licence: Apache-2.0 with LLVM exceptions.
