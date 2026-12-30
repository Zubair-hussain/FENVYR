# Standard C++ Modules: Header Units

### How to build projects using header units

**Warning:** The support for header units, including related command line options, is
experimental. There are still many unanswered questions about how tools
should interact with header units. The details described here may change in
the future.

#### Quick Start

The following example:

```c++
import <iostream>;
int main() {
  std::cout << "Hello World.\n";
}
```

could be compiled with:

```console
$ clang++ -std=c++20 -xc++-system-header --precompile iostream -o iostream.pcm
$ clang++ -std=c++20 -fmodule-file=iostream.pcm main.cpp
```

#### How to produce BMIs

Similar to named modules, `--precompile` can be used to produce a BMI.
However, that requires specifying that the input file is a header by using
`-xc++-system-header` or `-xc++-user-header`.

The `-fmodule-header={user,system}` option can also be used to produce a BMI
for header units which have a file extension like `.h` or `.hh`. The argument to
`-fmodule-header` specifies either the user search path or the system search
path. The default value for `-fmodule-header` is `user`. For example:

```c++
// foo.h
#include <iostream>
void Hello() {
  std::cout << "Hello World.\n";
}

// use.cpp
import "foo.h";
int main() {
  Hello();
}
```

could be compiled with:

```console
$ clang++ -std=c++20 -fmodule-header foo.h -o foo.pcm
$ clang++ -std=c++20 -fmodule-file=foo.pcm use.cpp
```

For headers which do not have a file extension, `-xc++-header` (or
`-xc++-system-header`, `-xc++-user-header`) must be used to specify the
file as a header. For example:

```c++
// use.cpp
import "foo.h";
int main() {
  Hello();
}
```

```console
$ clang++ -std=c++20 -fmodule-header=system -xc++-header iostream -o iostream.pcm
$ clang++ -std=c++20 -fmodule-file=iostream.pcm use.cpp
```

#### How to specify BMI dependencies

`-fmodule-file` can be used to specify a BMI dependency (or multiple times for
more than one BMI dependency).

With the existing implementation, `-fprebuilt-module-path` cannot be used for
header units (because they are nominally anonymous). For header units, use
`-fmodule-file` to include the relevant PCM file for each header unit.

This is expected to be solved in a future version of Clang either by the compiler
finding and specifying `-fmodule-file` automatically, or by the use of a
module-mapper that understands how to map the header name to their PCMs.

#### Compiling a header unit to an object file

A header unit cannot be compiled to an object file due to the semantics of
header units. For example:

```console
$ clang++ -std=c++20 -xc++-system-header --precompile iostream -o iostream.pcm
# This is not allowed!
$ clang++ iostream.pcm -c -o iostream.o
```

#### Include translation

The C++ standard allows vendors to convert `#include header-name` to
`import header-name;` when possible. Currently, Clang does this translation
for the `#include` in the global module fragment. For example, the following
example:

```c++
module;
import <iostream>;
export module M;
export void Hello() {
  std::cout << "Hello.\n";
}
```

is the same as this example:

```c++
module;
#include <iostream>
export module M;
export void Hello() {
    std::cout << "Hello.\n";
}
```

```console
$ clang++ -std=c++20 -xc++-system-header --precompile iostream -o iostream.pcm
$ clang++ -std=c++20 -fmodule-file=iostream.pcm --precompile M.cppm -o M.cpp
```

In the latter example, Clang can find the BMI for `<iostream>` and so it
tries to replace the `#include <iostream>` with `import <iostream>;`
automatically.

### Differences between Clang modules and header units

Header units have similar semantics to Clang modules. The semantics of both are
like headers. Therefore, header units can be mimicked by Clang modules as in
the following example:

```c++
module "iostream" {
  export *
  header "/path/to/libstdcxx/iostream"
}
```

```console
$ clang++ -std=c++20 -fimplicit-modules -fmodule-map-file=.modulemap main.cpp
```

This example is simplified when using libc++:

```console
$ clang++ -std=c++20 main.cpp -fimplicit-modules -fimplicit-module-maps
```

because libc++ already supplies a
[module map](https://github.com/llvm/llvm-project/blob/main/libcxx/include/module.modulemap.in).

This raises the question: why are header units not implemented through Clang
modules?

This is primarily because Clang modules have more hierarchical semantics when
wrapping multiple headers together as one module, which is not supported by
Standard C++ Header units. We want to avoid the impression that these
additional semantics get interpreted as Standard C++ behavior.

Another reason is that there are proposals to introduce module mappers to the
C++ standard (for example, <https://wg21.link/p1184r2>). Reusing Clang's
`modulemap` may be more difficult if we need to introduce another module
mapper.

---
Source: Clang documentation by the LLVM project, https://clang.llvm.org/docs/StandardCPlusPlusModules.html. Licence: Apache-2.0 with LLVM exceptions.
