# abseil-cleanup-ctad

Suggests switching the initialization pattern of `absl::Cleanup`
instances from the factory function to class template argument
deduction (CTAD), in C++17 and higher.

```cpp
auto c1 = absl::MakeCleanup([] {});

const auto c2 = absl::MakeCleanup(std::function<void()>([] {}));
```

becomes

```cpp
absl::Cleanup c1 = [] {};

const absl::Cleanup c2 = std::function<void()>([] {});
```

---
Source: clang-tidy by the LLVM project, https://clang.llvm.org/extra/clang-tidy/checks/abseil/cleanup-ctad.html. Licence: Apache-2.0 with LLVM exceptions.
