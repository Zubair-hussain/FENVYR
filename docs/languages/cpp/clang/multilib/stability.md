# Multilib: Stability

Multilib via configuration file shall be considered an experimental feature
until LLVM 18, at which point `-print-multi-flags-experimental`
should be renamed to `-print-multi-flags`.
A toolchain can opt in to using this feature by including a `multilib.yaml`
file in its distribution, once support for it is added in relevant ToolChain
subclasses.
Once stability is reached, flags emitted by `-print-multi-flags`
should not be removed or changed, although new flags may be added.

---
Source: Clang documentation by the LLVM project, https://clang.llvm.org/docs/Multilib.html. Licence: Apache-2.0 with LLVM exceptions.
