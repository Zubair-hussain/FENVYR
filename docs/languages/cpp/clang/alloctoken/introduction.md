# Allocation Tokens: Introduction

Clang provides support for allocation tokens to enable allocator-level heap
organization strategies. Clang assigns mode-dependent token IDs to allocation
calls; the runtime behavior depends entirely on the implementation of a
compatible memory allocator.

Possible allocator strategies include:

- **Security Hardening**: Placing allocations into separate, isolated heap
  partitions. For example, separating pointer-containing types from raw data
  can mitigate exploits that rely on overflowing a primitive buffer to corrupt
  object metadata.
- **Memory Layout Optimization**: Grouping related allocations to improve data
  locality and cache utilization.
- **Custom Allocation Policies**: Applying different management strategies to
  different partitions.

---
Source: Clang documentation by the LLVM project, https://clang.llvm.org/docs/AllocToken.html. Licence: Apache-2.0 with LLVM exceptions.
