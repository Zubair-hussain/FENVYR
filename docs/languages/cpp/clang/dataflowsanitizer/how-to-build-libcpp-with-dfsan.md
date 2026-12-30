# DataFlowSanitizer: How to build libc++ with DFSan

DFSan requires either all of your code to be instrumented or for uninstrumented
functions to be listed as `uninstrumented` in the `ABI list`.

If you'd like to have instrumented libc++ functions, then you need to build it
with DFSan instrumentation from source. Here is an example of how to build
libc++ and the libc++ ABI with data flow sanitizer instrumentation.

```console
mkdir libcxx-build
cd libcxx-build

# An example using ninja
cmake -GNinja -S <monorepo-root>/runtimes \
  -DCMAKE_C_COMPILER=clang \
  -DCMAKE_CXX_COMPILER=clang++ \
  -DLLVM_USE_SANITIZER="DataFlow" \
  -DLLVM_ENABLE_RUNTIMES="libcxx;libcxxabi"

ninja cxx cxxabi
```

Note: Ensure you are building with a sufficiently new version of Clang.

---
Source: Clang documentation by the LLVM project, https://clang.llvm.org/docs/DataFlowSanitizer.html. Licence: Apache-2.0 with LLVM exceptions.
