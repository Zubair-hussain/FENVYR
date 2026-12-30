# FAQ and How to Deal with Common False Positives: Unused Instance Variable

Q: How do I tell the static analyzer that I don't care about a specific unused instance variable in Objective-C?

When the analyzer sees that a value stored into a variable is never used, it is going to produce a message similar to this one:

```none
Instance variable 'commonName' in class 'HappyBird' is never used by the methods in its @implementation
```

You can add `__attribute__((unused))` to the instance variable declaration to suppress the warning.

---
Source: Clang documentation by the LLVM project, https://clang.llvm.org/docs/analyzer/user-docs/FAQ.html. Licence: Apache-2.0 with LLVM exceptions.
