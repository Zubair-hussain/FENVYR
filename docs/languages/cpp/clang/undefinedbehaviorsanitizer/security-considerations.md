# UndefinedBehaviorSanitizer: Security Considerations

UndefinedBehaviorSanitizer's runtime is meant for testing purposes and its usage
in production environment should be carefully considered from security
perspective as it may compromise the security of the resulting executable.
For security-sensitive applications consider using `Minimal Runtime`
or trap mode for all checks.

---
Source: Clang documentation by the LLVM project, https://clang.llvm.org/docs/UndefinedBehaviorSanitizer.html. Licence: Apache-2.0 with LLVM exceptions.
