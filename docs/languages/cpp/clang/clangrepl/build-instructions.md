# Clang-Repl: Build Instructions:

```console
$ cd llvm-project
$ mkdir build
$ cd build
$ cmake -DCMAKE_BUILD_TYPE=RelWithDebInfo -DLLVM_ENABLE_PROJECTS=clang -G "Unix Makefiles" ../llvm
```

**Note here**, above RelWithDebInfo - Debug / Release

```console
cmake --build . --target clang clang-repl -j n
   OR
cmake --build . --target clang clang-repl
```

**Clang-repl** is built under llvm-project/build/bin. Proceed into the directory **llvm-project/build/bin**

```console
./clang-repl
clang-repl>
```

---
Source: Clang documentation by the LLVM project, https://clang.llvm.org/docs/ClangRepl.html. Licence: Apache-2.0 with LLVM exceptions.
