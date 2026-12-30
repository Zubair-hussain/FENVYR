# Cross-compilation using Clang: Cross compilation issues

In GCC world, every host/target combination has its own set of binaries,
headers, libraries, etc. So, it's usually simple to download a package
with all files in, unzip to a directory and point the build system to
that compiler, that will know about its location and find all it needs to
when compiling your code.

On the other hand, Clang/LLVM is natively a cross-compiler, meaning that
one set of programs can compile to all targets by setting the `-target`
option. That makes it a lot easier for programmers wishing to compile to
different platforms and architectures, and for compiler developers that
only have to maintain one build system, and for OS distributions, that
need only one set of main packages.

But, as is true to any cross-compiler, and given the complexity of
different architectures, OS's and options, it's not always easy finding
the headers, libraries or binutils to generate target specific code.
So you'll need special options to help Clang understand what target
you're compiling to, where your tools are, etc.

Another problem is that compilers come with standard libraries only (like
`compiler-rt`, `libcxx`, `libgcc`, `libm`, etc), so you'll have to
find and make available to the build system, every other library required
to build your software, that is specific to your target. It's not enough to
have your host's libraries installed.

Finally, not all toolchains are the same, and consequently, not every Clang
option will work magically. Some options, like `--sysroot` (which
effectively changes the logical root for headers and libraries), assume
all your binaries and libraries are in the same directory, which may not
true when your cross-compiler was installed by the distribution's package
management. So, for each specific case, you may use more than one
option, and in most cases, you'll end up setting include paths (`-I`) and
library paths (`-L`) manually.

To sum up, different toolchains can:
: - be host/target specific or more flexible
  - be in a single directory, or spread out across your system
  - have different sets of libraries and headers by default
  - need special options, which your build system won't be able to figure
    out by itself

---
Source: Clang documentation by the LLVM project, https://clang.llvm.org/docs/CrossCompilation.html. Licence: Apache-2.0 with LLVM exceptions.
