# LLVM IR Generation for EH and Cleanups: Personality and ABI Selection

Each function with exception handling constructs is associated with a
personality function (e.g. \_\_gxx_personality_v0 for C++ on Linux). The
personality function determines the ABI-specifc EH behavior of the
function. The IR generation selects a personality function based on language
options and the target ABI (e.g., Itanium, MSVC SEH, SJLJ, Wasm EH). This
decision affects:

- Whether the IR uses landing pads or funclet pads.
- The shape of dispatch logic for catch and filter scopes.
- How termination or rethrow paths are modeled.
- Whether certain helper functions such as exception filters must be outlined.

Because the personality choice is made during IR generation, the CFG shape
directly reflects ABI-specific details.

---
Source: Clang documentation by the LLVM project, https://clang.llvm.org/docs/LLVMExceptionHandlingCodeGen.html. Licence: Apache-2.0 with LLVM exceptions.
