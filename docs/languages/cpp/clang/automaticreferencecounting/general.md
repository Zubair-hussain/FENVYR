# AutomaticReferenceCounting: General

Automatic Reference Counting implements automatic memory management for
Objective-C objects and blocks, freeing the programmer from the need to
explicitly insert retains and releases. It does not provide a cycle collector;
users must explicitly manage the lifetime of their objects, breaking cycles
manually or with weak or unsafe references.

ARC may be explicitly enabled with the compiler flag `-fobjc-arc`. It may
also be explicitly disabled with the compiler flag `-fno-objc-arc`. The last
of these two flags appearing on the compile line "wins".

If ARC is enabled, `__has_feature(objc_arc)` will expand to 1 in the
preprocessor. For more information about `__has_feature`, see the
`language extensions` document.

---
Source: Clang documentation by the LLVM project, https://clang.llvm.org/docs/AutomaticReferenceCounting.html. Licence: Apache-2.0 with LLVM exceptions.
