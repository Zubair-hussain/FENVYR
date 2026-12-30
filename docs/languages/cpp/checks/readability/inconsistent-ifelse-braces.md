# readability-inconsistent-ifelse-braces

Detects `if`/`else` statements where one branch uses braces and the other
does not.

Before:

```c++
if (condition) {
  statement;
} else
  statement;

if (condition)
  statement;

if (condition)
  statement;
else
  statement;
```

After:

```c++
if (condition) {
  statement;
} else {
  statement;
}

if (condition)
  statement;

if (condition)
  statement;
else
  statement;
```

---
Source: clang-tidy by the LLVM project, https://clang.llvm.org/extra/clang-tidy/checks/readability/inconsistent-ifelse-braces.html. Licence: Apache-2.0 with LLVM exceptions.
