# Sanitizer special case list: Goal and usage

Users of sanitizer tools, such as `AddressSanitizer`,
`HardwareAssistedAddressSanitizerDesign`, `ThreadSanitizer`,
`MemorySanitizer` or `UndefinedBehaviorSanitizer` may want to disable
or alter some checks for certain source-level entities to:

- speedup hot function, which is known to be correct;
- ignore a function that does some low-level magic (e.g. walks through the
  thread stack, bypassing the frame boundaries);
- ignore a known problem.

To achieve this, user may create a file listing the entities they want to
ignore, and pass it to clang at compile-time using
`-fsanitize-ignorelist` flag. See `UsersManual` for details.

---
Source: Clang documentation by the LLVM project, https://clang.llvm.org/docs/SanitizerSpecialCaseList.html. Licence: Apache-2.0 with LLVM exceptions.
