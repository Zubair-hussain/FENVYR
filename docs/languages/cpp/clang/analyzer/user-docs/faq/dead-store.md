# FAQ and How to Deal with Common False Positives: Dead Store

Q: How do I tell the static analyzer that I don't care about a specific dead store?

When the analyzer sees that a value stored into a variable is never used, it's going to produce a message similar to this one:

```none
Value stored to 'x' is never read
```

You can use the `(void)x;` idiom to acknowledge that there is a dead store in your code but you do not want it to be reported in the future.

---
Source: Clang documentation by the LLVM project, https://clang.llvm.org/docs/analyzer/user-docs/FAQ.html. Licence: Apache-2.0 with LLVM exceptions.
