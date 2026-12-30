# FAQ and How to Deal with Common False Positives: Null Pointer Dereference

Q: The analyzer reports a null dereference, but I know that the pointer is never null. How can I tell the analyzer that a pointer can never be null?

The reason the analyzer often thinks that a pointer can be null is because the preceding code checked compared it against null. If you are absolutely sure that it cannot be null, remove the preceding check and, preferably, add an assertion as well. For example:

```c
void usePointer(int *b);
int foo(int *b) {
  usePointer(b);
  return *b;
}
```

---
Source: Clang documentation by the LLVM project, https://clang.llvm.org/docs/analyzer/user-docs/FAQ.html. Licence: Apache-2.0 with LLVM exceptions.
