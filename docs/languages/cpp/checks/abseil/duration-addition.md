# abseil-duration-addition

Checks for cases where addition should be performed in the `absl::Time`
domain. When adding two values, and one is known to be an `absl::Time`,
we can infer that the other should be interpreted as an `absl::Duration`
of a similar scale, and make that inference explicit.

Examples:

```cpp
// Original - Addition in the integer domain
int x;
absl::Time t;
int result = absl::ToUnixSeconds(t) + x;

// Suggestion - Addition in the absl::Time domain
int result = absl::ToUnixSeconds(t + absl::Seconds(x));
```

---
Source: clang-tidy by the LLVM project, https://clang.llvm.org/extra/clang-tidy/checks/abseil/duration-addition.html. Licence: Apache-2.0 with LLVM exceptions.
