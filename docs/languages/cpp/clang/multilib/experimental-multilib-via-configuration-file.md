# Multilib: EXPERIMENTAL Multilib via configuration file

Some Clang toolchains support loading multilib configuration from a
`multilib.yaml` configuration file. This is currently supported on Linux,
Windows, and Baremetal toolchains.

A `multilib.yaml` configuration file specifies which multilib variants are
available, their relative location, what compilation options were used to build
them, and the criteria by which they are selected.

---
Source: Clang documentation by the LLVM project, https://clang.llvm.org/docs/Multilib.html. Licence: Apache-2.0 with LLVM exceptions.
