# FAQ and How to Deal with Common False Positives: Intentional Nullability Violation

Q: How do I tell the analyzer that I am intentionally violating nullability?

In some cases, it may make sense for methods to intentionally violate nullability. For example, your method may — for reasons of backward compatibility — chose to return nil and log an error message in a method with a non-null return type when the client violated a documented precondition rather than check the precondition with `NSAssert()`. In these cases, you can suppress the analyzer warning with a cast:

```objc
return (id _Nonnull)nil;
```

Note that this cast does not affect code generation.

---
Source: Clang documentation by the LLVM project, https://clang.llvm.org/docs/analyzer/user-docs/FAQ.html. Licence: Apache-2.0 with LLVM exceptions.
