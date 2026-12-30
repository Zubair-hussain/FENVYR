# OverflowBehaviorTypes: Interaction with Command-Line Flags and Sanitizer Special Case Lists

The `overflow_behavior` attribute interacts with sanitizers, `-ftrapv`,
`-fwrapv`, and Sanitizer Special Case Lists (SSCL) by wholly overriding these
global flags. The following table summarizes the interactions:

| Behavior                  | Default(No Flags) | -ftrapv | -fwrapv | Sanitizers       | SSCL           |
| ------------------------- | ----------------- | ------- | ------- | ---------------- | -------------- |
| `overflow_behavior(wrap)` | Wraps             | Wraps   | Wraps   | No report, Wraps | Overrides SSCL |
| `overflow_behavior(trap)` | Traps             | Traps   | Traps   | Reports          | Overrides SSCL |

It is important to note the distinction between signed and unsigned types. For
unsigned integers, which wrap on overflow by default, `overflow_behavior(trap)`
is particularly useful for enabling overflow checks. For signed integers, whose
overflow behavior is undefined by default, `overflow_behavior(wrap)` provides
a guaranteed wrapping behavior.

The `overflow_behavior` attribute can be used to override the behavior of
entries from a `SanitizerSpecialCaseList`. This is useful for allowlisting
specific types into overflow or truncation instrumentation.

---
Source: Clang documentation by the LLVM project, https://clang.llvm.org/docs/OverflowBehaviorTypes.html. Licence: Apache-2.0 with LLVM exceptions.
