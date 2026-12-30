# Clang Language Extensions: Extensions for Dynamic Analysis

Use `__has_feature(address_sanitizer)` to check if the code is being built
with `AddressSanitizer`.

Use `__has_feature(thread_sanitizer)` to check if the code is being built
with `ThreadSanitizer`.

Use `__has_feature(memory_sanitizer)` to check if the code is being built
with `MemorySanitizer`.

Use `__has_feature(dataflow_sanitizer)` to check if the code is being built
with `DataFlowSanitizer`.

Use `__has_feature(safe_stack)` to check if the code is being built
with `SafeStack`.

---
Source: Clang documentation by the LLVM project, https://clang.llvm.org/docs/LanguageExtensions.html. Licence: Apache-2.0 with LLVM exceptions.
