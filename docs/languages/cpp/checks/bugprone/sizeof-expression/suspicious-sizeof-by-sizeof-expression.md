# bugprone-sizeof-expression: Suspicious 'sizeof' by 'sizeof' expression

Multiplying `sizeof` expressions typically makes no sense and is probably a
logic error. In the following example, the programmer used `*` instead of
`/`.

```c++
const char kMessage[] = "Hello World!";
void getMessage(char* buf) {
  memcpy(buf, kMessage, sizeof(kMessage) * sizeof(char));  //  sizeof(kMessage) / sizeof(char)
}
```

This check may trigger on code using the arraysize macro. The following code is
working correctly but should be simplified by using only the `sizeof`
operator.

```c++
extern Object objects[100];
void InitializeObjects() {
  memset(objects, 0, arraysize(objects) * sizeof(Object));  // sizeof(objects)
}
```

---
Source: clang-tidy by the LLVM project, https://clang.llvm.org/extra/clang-tidy/checks/bugprone/sizeof-expression.html. Licence: Apache-2.0 with LLVM exceptions.
