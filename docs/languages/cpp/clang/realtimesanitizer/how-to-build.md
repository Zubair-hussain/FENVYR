# RealtimeSanitizer: How to build

Build LLVM/Clang with [CMake](https://llvm.org/docs/CMake.html) and enable the
`compiler-rt` runtime. An example CMake configuration that will allow for the
use/testing of RealtimeSanitizer:

```console
$ cmake -DCMAKE_BUILD_TYPE=Release -DLLVM_ENABLE_PROJECTS="clang" -DLLVM_ENABLE_RUNTIMES="compiler-rt" <path to source>/llvm
```

---
Source: Clang documentation by the LLVM project, https://clang.llvm.org/docs/RealtimeSanitizer.html. Licence: Apache-2.0 with LLVM exceptions.
