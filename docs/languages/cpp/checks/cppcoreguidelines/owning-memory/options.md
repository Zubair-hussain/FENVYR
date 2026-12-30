# cppcoreguidelines-owning-memory: Options

**`LegacyResourceProducers`**

Semicolon-separated list of fully qualified names of legacy functions that create
resources but cannot introduce `gsl::owner<>`.
Default is `::malloc;::aligned_alloc;::realloc;::calloc;::fopen;::freopen;::tmpfile`.

**`LegacyResourceConsumers`**

Semicolon-separated list of fully qualified names of legacy functions expecting
resource owners as pointer arguments but cannot introduce `gsl::owner<>`.
Default is `::free;::realloc;::freopen;::fclose`.

---
Source: clang-tidy by the LLVM project, https://clang.llvm.org/extra/clang-tidy/checks/cppcoreguidelines/owning-memory.html. Licence: Apache-2.0 with LLVM exceptions.
