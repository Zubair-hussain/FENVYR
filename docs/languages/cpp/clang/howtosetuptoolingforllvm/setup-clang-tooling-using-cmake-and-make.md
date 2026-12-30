# How To Setup Clang Tooling For LLVM: Setup Clang Tooling Using CMake and Make

If you intend to use make to build LLVM, you should have CMake 2.8.6 or
later installed (can be found [here](https://cmake.org)).

First, you need to generate Makefiles for LLVM with CMake. You need to
make a build directory and run CMake from it:

```console
$ mkdir your/build/directory
$ cd your/build/directory
$ cmake -DCMAKE_EXPORT_COMPILE_COMMANDS=ON path/to/llvm/sources
```

If you want to use clang instead of GCC, you can add
`-DCMAKE_C_COMPILER=/path/to/clang -DCMAKE_CXX_COMPILER=/path/to/clang++`.
You can also use `ccmake`, which provides a curses interface to configure
CMake variables.

As a result, the new `compile_commands.json` file should appear in the
current directory. You should link it to the LLVM source tree so that
Clang Tooling is able to use it:

```console
$ ln -s $PWD/compile_commands.json path/to/llvm/source/
```

Now you are ready to build and test LLVM using make:

```console
$ make check-all
```

---
Source: Clang documentation by the LLVM project, https://clang.llvm.org/docs/HowToSetupToolingForLLVM.html. Licence: Apache-2.0 with LLVM exceptions.
