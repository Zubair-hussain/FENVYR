# bugprone-terminating-continue

Detects `do while` loops with a condition always evaluating to false that
have a `continue` statement, as this `continue` terminates the loop
effectively.

```cpp
void f() {
do {
  // some code
  continue; // terminating continue
  // some other code
} while(false);
```

---
Source: clang-tidy by the LLVM project, https://clang.llvm.org/extra/clang-tidy/checks/bugprone/terminating-continue.html. Licence: Apache-2.0 with LLVM exceptions.
