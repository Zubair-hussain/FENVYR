# LLVM IR Generation for EH and Cleanups: Exceptional Cleanups and EH Dispatch

Exceptional exits (`throw`, `invoke` unwinds) are routed through EH cleanup
entries, which are reached via a landing pad or a funclet dispatch block,
depending on the target ABI.

For Itanium-style EH (such as is used on x86-64 Linux), the IR uses `invoke`
to call potentially-throwing operations and a `landingpad` instruction to
capture the exception and selector values. The landing pad aggregates any
catch and cleanup clauses for the current scope, and branches to a dispatch
block that compares the selector to type IDs and jumps to the appropriate
handler.

For Windows, LLVM IR uses funclet-style EH: `catchswitch` and `catchpad` for
handlers, and `cleanuppad` for cleanups, with `catchret` and `cleanupret`
edges to resume normal flow. The personality function determines how these pads
are interpreted by the backend.

---
Source: Clang documentation by the LLVM project, https://clang.llvm.org/docs/LLVMExceptionHandlingCodeGen.html. Licence: Apache-2.0 with LLVM exceptions.
