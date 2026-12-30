# HIP Support: Small Example

Given the following C++ code:

```C++
bool has_the_answer(const std::vector<int>& v) {
  return std::find(std::execution::par_unseq, std::cbegin(v), std::cend(v), 42) != std::cend(v);
}
```

if Clang is invoked with the `--hipstdpar --offload-arch=foo` flags, the call
to `find` will be offloaded to an accelerator that is part of the `foo`
target family. If either `foo` or its runtime environment do not support
transparent on-demand paging (such as e.g. that provided in Linux via
[HMM](https://docs.kernel.org/mm/hmm.html)), it is necessary to also include
the `--hipstdpar-interpose-alloc` flag. If the accelerator specific algorithm
library `foo` uses doesn't have an implementation of a particular algorithm,
execution seamlessly falls back to the host CPU. It is legal to specify multiple
`--offload-arch`s. All the flags we introduce, as well as a thorough view of
various restrictions an their implementations, will be provided below.

---
Source: Clang documentation by the LLVM project, https://clang.llvm.org/docs/HIPSupport.html. Licence: Apache-2.0 with LLVM exceptions.
