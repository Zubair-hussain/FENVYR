# ConcurrencySanitizer: How to build

Build LLVM/Clang with [CMake](https://llvm.org/docs/CMake.html). To enable
offloading support, the easiest configuration is provided in a CMake cache file.

```sh
cmake ../llvm -G Ninja                       \
    -C ../offload/cmake/caches/Offload.cmake \
    -DCMAKE_BUILD_TYPE=Release               \
    -DCMAKE_INSTALL_PREFIX=<PATH>
```

---
Source: Clang documentation by the LLVM project, https://clang.llvm.org/docs/ConcurrencySanitizer.html. Licence: Apache-2.0 with LLVM exceptions.
