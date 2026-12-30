# Standard C++ Modules: Discovering Dependencies

Without use of modules, all the translation units in a project can be compiled
in parallel. However, the presence of module units requires compiling the
translation units in a topological order.

The `clang-scan-deps` tool can extract dependency information and produce a
JSON file conforming to the specification described in
[P1689](https://www.open-std.org/jtc1/sc22/wg21/docs/papers/2022/p1689r5.html).
Only named modules are supported currently.

A compilation database is needed when using `clang-scan-deps`. See
`JSON Compilation Database Format Specification`
for more information about compilation databases. Note that the `output`
JSON attribute is necessary for `clang-scan-deps` to scan using the P1689
format. For example:

```c++
//--- M.cppm
export module M;
export import :interface_part;
import :impl_part;
export int Hello();

//--- interface_part.cppm
export module M:interface_part;
export void World();

//--- Impl.cpp
module;
#include <iostream>
module M;
void Hello() {
    std::cout << "Hello ";
}

//--- impl_part.cppm
module;
#include <string>
#include <iostream>
module M:impl_part;
import :interface_part;

std::string W = "World.";
void World() {
    std::cout << W << std::endl;
}

//--- User.cpp
import M;
import third_party_module;
int main() {
  Hello();
  World();
  return 0;
}
```

And here is the compilation database:

```text
[
{
    "directory": ".",
    "command": "<path-to-compiler-executable>/clang++ -std=c++20 M.cppm -c -o M.o",
    "file": "M.cppm",
    "output": "M.o"
},
{
    "directory": ".",
    "command": "<path-to-compiler-executable>/clang++ -std=c++20 Impl.cpp -c -o Impl.o",
    "file": "Impl.cpp",
    "output": "Impl.o"
},
{
    "directory": ".",
    "command": "<path-to-compiler-executable>/clang++ -std=c++20 impl_part.cppm -c -o impl_part.o",
    "file": "impl_part.cppm",
    "output": "impl_part.o"
},
{
    "directory": ".",
    "command": "<path-to-compiler-executable>/clang++ -std=c++20 interface_part.cppm -c -o interface_part.o",
    "file": "interface_part.cppm",
    "output": "interface_part.o"
},
{
    "directory": ".",
    "command": "<path-to-compiler-executable>/clang++ -std=c++20 User.cpp -c -o User.o",
    "file": "User.cpp",
    "output": "User.o"
}
]
```

To get the dependency information in P1689 format, use:

```console
$ clang-scan-deps -format=p1689 -compilation-database P1689.json
```

to get:

```text
{
  "revision": 0,
  "rules": [
    {
      "primary-output": "Impl.o",
      "requires": [
        {
          "logical-name": "M",
          "source-path": "M.cppm"
        }
      ]
    },
    {
      "primary-output": "M.o",
      "provides": [
        {
          "is-interface": true,
          "logical-name": "M",
          "source-path": "M.cppm"
        }
      ],
      "requires": [
        {
          "logical-name": "M:interface_part",
          "source-path": "interface_part.cppm"
        },
        {
          "logical-name": "M:impl_part",
          "source-path": "impl_part.cppm"
        }
      ]
    },
    {
      "primary-output": "User.o",
      "requires": [
        {
          "logical-name": "M",
          "source-path": "M.cppm"
        },
        {
          "logical-name": "third_party_module"
        }
      ]
    },
    {
      "primary-output": "impl_part.o",
      "provides": [
        {
          "is-interface": false,
          "logical-name": "M:impl_part",
          "source-path": "impl_part.cppm"
        }
      ],
      "requires": [
        {
          "logical-name": "M:interface_part",
          "source-path": "interface_part.cppm"
        }
      ]
    },
    {
      "primary-output": "interface_part.o",
      "provides": [
        {
          "is-interface": true,
          "logical-name": "M:interface_part",
          "source-path": "interface_part.cppm"
        }
      ]
    }
  ],
  "version": 1
}
```

See the P1689 paper for the meaning of the fields.

Getting dependency information per file with finer-grained control (such as
scanning generated source files) is possible. For example:

```console
$ clang-scan-deps -format=p1689 -- <path-to-compiler-executable>/clang++ -std=c++20 impl_part.cppm -c -o impl_part.o
```

will produce:

```text
{
  "revision": 0,
  "rules": [
    {
      "primary-output": "impl_part.o",
      "provides": [
        {
          "is-interface": false,
          "logical-name": "M:impl_part",
          "source-path": "impl_part.cppm"
        }
      ],
      "requires": [
        {
          "logical-name": "M:interface_part"
        }
      ]
    }
  ],
  "version": 1
}
```

Individual command line options can be specified after `--`.
`clang-scan-deps` will extract the necessary information from the specified
options. Note that the path to the compiler executable needs to be specified
explicitly instead of using `clang++` directly.

Module maps can also introduce module dependencies by translating includes to
imports. For example:

```c++
// a.modulemap
module a {
  header "a.h"
}

// use.cpp
#include "a.h"
```

```console
$ clang-scan-deps -format=p1689 -- <path-to-compiler-executable>/clang++ \
    -std=c++20 use.cpp -c -o use.o -fmodule-map-file=a.modulemap
```

The rule for `use.o` contains a requirement for `a`:

```text
{
  "primary-output": "use.o",
  "requires": [
    {
      "logical-name": "a"
    }
  ]
}
```

Users may want the scanner to get the transitive dependency information for
headers. Otherwise, the project has to be scanned twice, once for headers and
once for modules. To address this, `clang-scan-deps` will recognize the
specified preprocessor options in the given command line and generate the
corresponding dependency information. For example:

```console
$ clang-scan-deps -format=p1689 -- ../bin/clang++ -std=c++20 impl_part.cppm -c -o impl_part.o -MD -MT impl_part.ddi -MF impl_part.dep
$ cat impl_part.dep
```

will produce:

```text
impl_part.ddi: \
  /usr/include/bits/wchar.h /usr/include/bits/types/wint_t.h \
  /usr/include/bits/types/mbstate_t.h \
  /usr/include/bits/types/__mbstate_t.h /usr/include/bits/types/__FILE.h \
  /usr/include/bits/types/FILE.h /usr/include/bits/types/locale_t.h \
  /usr/include/bits/types/__locale_t.h \
  ...
```

When `clang-scan-deps` detects the `-MF` option, it will try to write the
dependency information for headers to the file specified by `-MF`.

### Possible Issues: Failed to find system headers

If encountering an error like `fatal error: 'stddef.h' file not found`,
the specified `<path-to-compiler-executable>/clang++` probably refers to a
symlink instead of a real binary. There are four potential solutions to the
problem:

1. Point the specified compiler executable to the real binary instead of the
   symlink.

2. Invoke `<path-to-compiler-executable>/clang++ -print-resource-dir` to get
   the corresponding resource directory for your compiler and add that
   directory to the include search paths manually in the build scripts.

3. For build systems that use a compilation database as the input for
   `clang-scan-deps`, the build system can add the
   `--resource-dir-recipe invoke-compiler` option when executing
   `clang-scan-deps` to calculate the resource directory dynamically.
   The calculation happens only once for a unique `<path-to-compiler-executable>/clang++`.

4. For build systems that invoke `clang-scan-deps` per file, repeatedly
   calculating the resource directory may be inefficient. In such cases, the
   build system can cache the resource directory and specify
   `-resource-dir <resource-dir>` explicitly, as in:

   ```console
   $ clang-scan-deps -format=p1689 -- <path-to-compiler-executable>/clang++ -std=c++20 -resource-dir <resource-dir> mod.cppm -c -o mod.o
   ```

---
Source: Clang documentation by the LLVM project, https://clang.llvm.org/docs/StandardCPlusPlusModules.html. Licence: Apache-2.0 with LLVM exceptions.
