# abseil-unchecked-statusor-access: Known limitations

This is a non-exhaustive list of constructs that are currently not
modelled in the check and will lead to false positives:

- [Checking a StatusOr and then capturing it in a lambda](#lambdas)
- [Indexing into a container with the same index](#containers)
- [Project specific helper-functions](#uncommonapi),
- [Functions with a stable return value](#functionstability)
- **Any** [cross-function reasoning](#crossfunction). This is by
  design and will not change in the future.

---
Source: clang-tidy by the LLVM project, https://clang.llvm.org/extra/clang-tidy/checks/abseil/unchecked-statusor-access.html. Licence: Apache-2.0 with LLVM exceptions.
