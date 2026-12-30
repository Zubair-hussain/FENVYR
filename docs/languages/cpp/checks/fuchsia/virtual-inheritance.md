# fuchsia-virtual-inheritance

Warns if classes are defined with virtual inheritance.

For example, classes should not be defined with virtual inheritance:

```cpp
class B : public virtual A {};   // warning
```

See the features disallowed in Fuchsia at <https://fuchsia.dev/fuchsia-src/development/languages/c-cpp/cxx>

---
Source: clang-tidy by the LLVM project, https://clang.llvm.org/extra/clang-tidy/checks/fuchsia/virtual-inheritance.html. Licence: Apache-2.0 with LLVM exceptions.
