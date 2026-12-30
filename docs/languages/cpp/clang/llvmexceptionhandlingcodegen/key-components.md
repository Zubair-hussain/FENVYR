# LLVM IR Generation for EH and Cleanups: Key Components

The LLVM IR generation for EH and cleanups is spread across several core
components:

- `CodeGenModule` owns module-wide state such as the LLVM module, target
  information, and the selected EH personality function. It provides access to
  ABI helpers via `CGCXXABI` and target-specific hooks.
- `CodeGenFunction` manages per-function state and IR building. It owns the
  `EHScopeStack`, tracks the current insertion point, and emits blocks, calls,
  and branches. Most cleanup and EH control flow is built here.
- `EHScopeStack` is the central stack of scopes used to model EH and cleanup
  semantics. It stores `EHCleanupScope` entries for cleanups, along with
  `EHCatchScope`, `EHFilterScope`, and `EHTerminateScope` for handlers and
  termination logic.
- `EHCleanupScope` stores the cleanup object plus state data (active flags,
  fixup depth, and enclosing scope links). When a cleanup scope is popped,
  `CodeGenFunction` decides whether to emit a normal cleanup block, an EH
  cleanup entry, or both.
- Cleanup emission helpers implement the mechanics of branching through
  cleanups, threading fixups, and emitting cleanup blocks.
- Exception emission helpers implement landing pads, dispatch blocks,
  personality selection, and helper routines for try/catch, filters, and
  terminate handling.
- `CGCXXABI` (and its ABI-specific implementations such as
  `ItaniumCXXABI` and `MicrosoftCXXABI`) provide ABI-specific lowering for
  throws, catch handling, and destructor emission details.
- The cleanup and exception handling code generation is driven by the flow of
  `CodeGenFunction` and its helper classes traversing the AST to emit IR for
  C++ expressions, classes, and statements.

AST traversal in `CodeGenFunction` emits code and pushes cleanups or EH scopes,
`EHScopeStack` records scope nesting, cleanup and exception helpers materialize
the CFG as scopes are popped, and `CGCXXABI` supplies ABI-specific details for
landing pads or funclets.

---
Source: Clang documentation by the LLVM project, https://clang.llvm.org/docs/LLVMExceptionHandlingCodeGen.html. Licence: Apache-2.0 with LLVM exceptions.
