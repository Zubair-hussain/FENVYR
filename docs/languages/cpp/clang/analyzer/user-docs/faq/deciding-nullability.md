# FAQ and How to Deal with Common False Positives: Deciding Nullability

Q: How do I decide whether a method's return type should be `_Nullable` or `_Nonnull`?

Depending on the implementation of the method, this puts you in one of five situations:

1. You actually never return nil.
2. You do return nil sometimes, and callers are supposed to handle that. This includes cases where your method is documented to return nil given certain inputs.
3. You return nil based on some external condition (such as an out-of-memory error), but the client can't do anything about it either.
4. You return nil only when the caller passes input documented to be invalid. That means it's the client's fault.
5. You return nil in some totally undocumented case.

In (1) you should annotate the method as returning a `_Nonnull` object.

In (2) the method should be marked `_Nullable`.

In (3) you should probably annotate the method `_Nonnull`. Why? Because no callers will actually check for nil, given that they can't do anything about the situation and don't know what went wrong. At this point things have gone so poorly that there's basically no way to recover.

The least happy case is (4) because the resulting program will almost certainly either crash or just silently do the wrong thing. If this is a new method or you control the callers, you can use `NSParameterAssert()` (or the equivalent) to check the precondition and remove the nil return. But if you don't control the callers and they rely on this behavior, you should return mark the method `_Nonnull` and return nil cast to `_Nonnull` anyway.

If you're in (5), document it, then figure out if you're now in (2), (3), or (4).

---
Source: Clang documentation by the LLVM project, https://clang.llvm.org/docs/analyzer/user-docs/FAQ.html. Licence: Apache-2.0 with LLVM exceptions.
