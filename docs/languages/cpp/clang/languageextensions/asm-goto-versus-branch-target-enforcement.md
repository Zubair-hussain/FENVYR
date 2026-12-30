# Clang Language Extensions: ASM Goto versus Branch Target Enforcement

Some target architectures implement branch target enforcement, by requiring
indirect (register-controlled) branch instructions to jump only to locations
marked by a special instruction (such as AArch64 `bti`).

The assembler code inside an `asm goto` statement is expected not to use a
branch instruction of that kind to transfer control to any of its destination
labels. Therefore, using a label in an `asm goto` statement does not cause
clang to put a `bti` or equivalent instruction at the label.

---
Source: Clang documentation by the LLVM project, https://clang.llvm.org/docs/LanguageExtensions.html. Licence: Apache-2.0 with LLVM exceptions.
