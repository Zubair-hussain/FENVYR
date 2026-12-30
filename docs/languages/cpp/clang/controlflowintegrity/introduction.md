# Control Flow Integrity: Introduction

Clang includes an implementation of a number of control flow integrity (CFI)
schemes, which are designed to abort the program upon detecting certain forms
of undefined behavior that can potentially allow attackers to subvert the
program's control flow. These schemes have been optimized for performance,
allowing developers to enable them in release builds.

To enable Clang's available CFI schemes, use the flag
`-fsanitize=cfi`. You can also enable a subset of available
`schemes`. As currently implemented, all schemes
except for `kcfi` rely on link-time optimization (LTO); so it is
required to specify `-flto` or `-flto=thin`, and the linker used
must support LTO, for example via the [gold plugin].

To allow the checks to be implemented efficiently, the program must
be structured such that certain object files are compiled with CFI
enabled, and are statically linked into the program. This may preclude
the use of shared libraries in some cases.

The compiler will only produce CFI checks for a class if it can infer hidden
LTO visibility for that class. LTO visibility is a property of a class that
is inferred from flags and attributes. For more details, see the documentation
for `LTO visibility`.

The `-fsanitize=cfi-{vcall,nvcall,derived-cast,unrelated-cast}` flags
require that a `-fvisibility=` flag also be specified. This is because the
default visibility setting is `-fvisibility=default`, which would disable
CFI checks for classes without visibility attributes. Most users will want
to specify `-fvisibility=hidden`, which enables CFI checks for such classes.

When using `-fsanitize=cfi*` with `-flto=thin`, it is recommended
to reduce link times by passing `-funique-source-file-names`, provided
that your program is compatible with it.

Experimental support for `cross-DSO control flow integrity` exists that does not require classes to have hidden LTO
visibility. This cross-DSO support has unstable ABI at this time.

---
Source: Clang documentation by the LLVM project, https://clang.llvm.org/docs/ControlFlowIntegrity.html. Licence: Apache-2.0 with LLVM exceptions.
