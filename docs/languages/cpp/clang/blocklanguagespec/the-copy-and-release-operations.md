# Language Specification for Blocks: The Copy and Release Operations

The compiler and runtime provide `copy` and
`release` operations for Block references that create and,
in matched use, release allocated storage for referenced Blocks.

The copy operation `Block_copy()` is styled as a function that takes
an arbitrary Block reference and returns a Block reference of the same
type. The release operation, `Block_release()`, is styled as a
function that takes an arbitrary Block reference and, if dynamically
matched to a Block copy operation, allows recovery of the referenced
allocated memory.

---
Source: Clang documentation by the LLVM project, https://clang.llvm.org/docs/BlockLanguageSpec.html. Licence: Apache-2.0 with LLVM exceptions.
