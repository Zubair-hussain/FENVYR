# Control Flow Integrity: Ignorelist

A `SanitizerSpecialCaseList` can be used to relax CFI checks for certain
source files, functions and types using the `src`, `fun` and `type`
entity types. Specific CFI modes can be be specified using `[section]`
headers.

```bash
# Suppress all CFI checking for code in a file.
src:bad_file.cpp
src:bad_header.h
# Ignore all functions with names containing MyFooBar.
fun:*MyFooBar*
# Ignore all types in the standard library.
type:std::*
# Disable only unrelated cast checks for this function
[cfi-unrelated-cast]
fun:*UnrelatedCast*
# Disable CFI call checks for this function without affecting cast checks
[cfi-vcall|cfi-nvcall|cfi-icall]
fun:*BadCall*
```

---
Source: Clang documentation by the LLVM project, https://clang.llvm.org/docs/ControlFlowIntegrity.html. Licence: Apache-2.0 with LLVM exceptions.
