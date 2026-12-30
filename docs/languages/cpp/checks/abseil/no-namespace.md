# abseil-no-namespace

Ensures code does not open `namespace absl` as that violates Abseil's
compatibility guidelines. Code should not open `namespace absl` as that
conflicts with Abseil's compatibility guidelines and may result in breakage.

Any code that uses:

```cpp
namespace absl {
 ...
}
```

will be prompted with a warning.

See [the full Abseil compatibility guidelines](https://abseil.io/about/compatibility) for more information.

---
Source: clang-tidy by the LLVM project, https://clang.llvm.org/extra/clang-tidy/checks/abseil/no-namespace.html. Licence: Apache-2.0 with LLVM exceptions.
