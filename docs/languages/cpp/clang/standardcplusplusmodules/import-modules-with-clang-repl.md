# Standard C++ Modules: Import modules with clang-repl

`clang-repl` supports importing C++20 named modules. For example:

```c++
// M.cppm
export module M;
export const char* Hello() {
    return "Hello Interpreter for Modules!";
}
```

The named module still needs to be compiled ahead of time.

```console
$ clang++ -std=c++20 M.cppm --precompile -o M.pcm
$ clang++ M.pcm -c -o M.o
$ clang++ -shared M.o -o libM.so
```

Note that the module unit needs to be compiled as a dynamic library so that
`clang-repl` can load the object files of the module units. Then it is
possible to import module `M` in clang-repl.

```console
$ clang-repl -Xcc=-std=c++20 -Xcc=-fprebuilt-module-path=.
# We need to load the dynamic library first before importing the modules.
clang-repl> %lib libM.so
clang-repl> import M;
clang-repl> extern "C" int printf(const char *, ...);
clang-repl> printf("%s\n", Hello());
Hello Interpreter for Modules!
clang-repl> %quit
```

---
Source: Clang documentation by the LLVM project, https://clang.llvm.org/docs/StandardCPlusPlusModules.html. Licence: Apache-2.0 with LLVM exceptions.
