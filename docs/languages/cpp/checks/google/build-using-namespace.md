# google-build-using-namespace

Finds `using namespace` directives.

The check implements the following rule of the
[Google C++ Style Guide](https://google.github.io/styleguide/cppguide.html#Namespaces):

> You may not use a using-directive to make all names from a namespace
> available.

```cpp
// Forbidden -- This pollutes the namespace.
using namespace foo;
```

Corresponding cpplint.py check name: `build/namespaces`.

---
Source: clang-tidy by the LLVM project, https://clang.llvm.org/extra/clang-tidy/checks/google/build-using-namespace.html. Licence: Apache-2.0 with LLVM exceptions.
