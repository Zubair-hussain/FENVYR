# How To Setup Clang Tooling For LLVM: Using Ninja Build System

Optionally you can use the [Ninja] build system instead of make. It is
aimed at making your builds faster. Currently this step will require
building Ninja from sources.

To take advantage of using Clang Tools along with Ninja build you need
at least CMake 2.8.9.

Clone the Ninja git repository and build Ninja from sources:

```console
$ git clone git://github.com/martine/ninja.git
$ cd ninja/
$ ./bootstrap.py
```

This will result in a single binary `ninja` in the current directory.
It doesn't require installation and can just be copied to any location
inside `$PATH`, say `/usr/local/bin/`:

```console
$ sudo cp ninja /usr/local/bin/
$ sudo chmod a+rx /usr/local/bin/ninja
```

After doing all of this, you'll need to generate Ninja build files for
LLVM with CMake. You need to make a build directory and run CMake from
it:

```console
$ mkdir your/build/directory
$ cd your/build/directory
$ cmake -G Ninja -DCMAKE_EXPORT_COMPILE_COMMANDS=ON path/to/llvm/sources
```

If you want to use clang instead of GCC, you can add
`-DCMAKE_C_COMPILER=/path/to/clang -DCMAKE_CXX_COMPILER=/path/to/clang++`.
You can also use `ccmake`, which provides a curses interface to configure
CMake variables in an interactive manner.

As a result, the new `compile_commands.json` file should appear in the
current directory. You should link it to the LLVM source tree so that
Clang Tooling is able to use it:

```console
$ ln -s $PWD/compile_commands.json path/to/llvm/source/
```

Now you are ready to build and test LLVM using Ninja:

```console
$ ninja check-all
```

Other target names can be used in the same way as with make.

[ninja]: https://ninja-build.org/

---
Source: Clang documentation by the LLVM project, https://clang.llvm.org/docs/HowToSetupToolingForLLVM.html. Licence: Apache-2.0 with LLVM exceptions.
