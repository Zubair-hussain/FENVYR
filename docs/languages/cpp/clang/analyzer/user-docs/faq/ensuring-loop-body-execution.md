# FAQ and How to Deal with Common False Positives: Ensuring Loop Body Execution

Q: The analyzer assumes that a loop body is never entered. How can I tell it that the loop body will be entered at least once?

In cases where you know that a loop will always be entered at least once, you can use assertions to inform the analyzer. For example:

```c
int foo(int length) {
  int x = 0;
  assert(length > 0);
  for (int i = 0; i < length; i++)
    x += 1;
  return length/x;
}
```

By adding `assert(length > 0)` in the beginning of the function, you tell the analyzer that your code is never expecting a zero or a negative value, so it won't need to test the correctness of those paths.

---
Source: Clang documentation by the LLVM project, https://clang.llvm.org/docs/analyzer/user-docs/FAQ.html. Licence: Apache-2.0 with LLVM exceptions.
