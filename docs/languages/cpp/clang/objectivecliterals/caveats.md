# Objective-C Literals: Caveats

Objects created using the literal or boxed expression syntax are not
guaranteed to be uniqued by the runtime, but nor are they guaranteed to
be newly-allocated. As such, the result of performing direct comparisons
against the location of an object literal (using `==`, `!=`, `<`,
`<=`, `>`, or `>=`) is not well-defined. This is usually a simple
mistake in code that intended to call the `isEqual:` method (or the
`compare:` method).

This caveat applies to compile-time string literals as well.
Historically, string literals (using the `@"..."` syntax) have been
uniqued across translation units during linking. This is an
implementation detail of the compiler and should not be relied upon. If
you are using such code, please use global string constants instead
(`NSString * const MyConst = @"..."`) or use `isEqual:`.

---
Source: Clang documentation by the LLVM project, https://clang.llvm.org/docs/ObjectiveCLiterals.html. Licence: Apache-2.0 with LLVM exceptions.
