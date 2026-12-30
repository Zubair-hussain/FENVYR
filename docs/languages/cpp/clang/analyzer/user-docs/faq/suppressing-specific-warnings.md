# FAQ and How to Deal with Common False Positives: Suppressing Specific Warnings

Q: How can I suppress a specific analyzer warning?

When you encounter an analyzer bug/false positive, check if it's one of the issues discussed above or if the analyzer [annotations](Annotations.md#custom-assertion-handlers) can resolve the issue by helping the static analyzer understand the code better. Second, please [report it](FilingBugs.md) to help us improve user experience.

Sometimes there's really no "good" way to eliminate the issue. In such cases you can "silence" it directly by annotating the problematic line of code with the help of Clang attribute 'suppress':

```c
int foo() {
  int *x = nullptr;
  ...
  [[clang::suppress]] {
    // all warnings in this scope are suppressed
    int y = *x;
  }

  // null pointer dereference warning suppressed on the next line
  [[clang::suppress]]
  return *x
}

int bar(bool coin_flip) {
  // suppress all memory leak warnings about this allocation
  [[clang::suppress]]
  int *result = (int *)malloc(sizeof(int));

  if (coin_flip)
    return 0;      // including this leak path

  return *result;  // as well as this leak path
}
```

---
Source: Clang documentation by the LLVM project, https://clang.llvm.org/docs/analyzer/user-docs/FAQ.html. Licence: Apache-2.0 with LLVM exceptions.
