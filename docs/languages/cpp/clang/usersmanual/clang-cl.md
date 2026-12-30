# Clang Compiler User's Manual: clang-cl

clang-cl is an alternative command-line interface to Clang, designed for
compatibility with the Visual C++ compiler, cl.exe.

To enable clang-cl to find system headers, libraries, and the linker when run
from the command-line, it should be executed inside a Visual Studio Native Tools
Command Prompt or a regular Command Prompt where the environment has been set
up using e.g. [vcvarsall.bat](https://msdn.microsoft.com/en-us/library/f2ccy3wt.aspx).

clang-cl can also be used from inside Visual Studio by selecting the LLVM
Platform Toolset. The toolset is not part of the installer, but may be installed
separately from the
[Visual Studio Marketplace](https://marketplace.visualstudio.com/items?itemName=LLVMExtensions.llvm-toolchain).
To use the toolset, select a project in Solution Explorer, open its Property
Page (Alt+F7), and in the "General" section of "Configuration Properties"
change "Platform Toolset" to LLVM. Doing so enables an additional Property
Page for selecting the clang-cl executable to use for builds.

To use the toolset with MSBuild directly, invoke it with e.g.
`/p:PlatformToolset=LLVM`. This allows trying out the clang-cl toolchain
without modifying your project files.

It's also possible to point MSBuild at clang-cl without changing toolset by
passing `/p:CLToolPath=c:\llvm\bin /p:CLToolExe=clang-cl.exe`.

When using CMake and the Visual Studio generators, the toolset can be set with the `-T` flag:

```
cmake -G"Visual Studio 16 2019" -T LLVM ..
```

When using CMake with the Ninja generator, set the `CMAKE_C_COMPILER` and
`CMAKE_CXX_COMPILER` variables to clang-cl:

```
cmake -GNinja -DCMAKE_C_COMPILER="c:/Program Files (x86)/LLVM/bin/clang-cl.exe"
    -DCMAKE_CXX_COMPILER="c:/Program Files (x86)/LLVM/bin/clang-cl.exe" ..
```

### Command-Line Options

To be compatible with cl.exe, clang-cl supports most of the same command-line
options. Those options can start with either `/` or `-`. It also supports
some of Clang's core options, such as the `-W` options.

Options that are known to clang-cl, but not currently supported, are ignored
with a warning. For example:

```
clang-cl.exe: warning: argument unused during compilation: '/AI'
```

To suppress warnings about unused arguments, use the `-Qunused-arguments` option.

Options that are not known to clang-cl will be ignored by default. Use the
`-Werror=unknown-argument` option in order to treat them as errors. If these
options are spelled with a leading `/`, they will be mistaken for a filename:

```
clang-cl.exe: error: no such file or directory: '/foobar'
```

Please [file a bug](https://github.com/llvm/llvm-project/issues/new?labels=clang-cl)
for any valid cl.exe flags that clang-cl does not understand.

The cl.exe compatibility options supported by clang-cl are listed in the
[clang-cl options](ClangCommandLineReference.md#clang-cl-options) section of
the `command line argument reference`.
clang-cl also accepts a subset of Clang's core options. Execute `clang-cl /?`
to see the full list of options supported by a given clang-cl.

#### The /clang: Option

When clang-cl is run with a set of `/clang:<arg>` options, it will gather all
of the `<arg>` arguments and process them as if they were passed to the clang
driver. This mechanism allows you to pass flags that are not exposed in the
clang-cl options or flags that have a different meaning when passed to the clang
driver. Regardless of where they appear in the command line, the `/clang:`
arguments are treated as if they were passed at the end of the clang-cl command
line.

#### The /Zc:dllexportInlines- Option

This causes the class-level `dllexport` and `dllimport` attributes to not apply
to inline member functions, as they otherwise would. For example, in the code
below `S::foo()` would normally be defined and exported by the DLL, but when
using the `/Zc:dllexportInlines-` flag it is not:

```c
struct __declspec(dllexport) S {
  void foo() {}
}
```

This has the benefit that the compiler doesn't need to emit a definition of
`S::foo()` in every translation unit where the declaration is included, as it
would otherwise do to ensure there's a definition in the DLL even if it's not
used there. If the declaration occurs in a header file that's widely used, this
can save significant compilation time and output size. It also reduces the
number of functions exported by the DLL similarly to what
`-fvisibility-inlines-hidden` does for shared objects on ELF and Mach-O.
Since the function declaration comes with an inline definition, users of the
library can use that definition directly instead of importing it from the DLL.

Note that the Microsoft Visual C++ compiler does not support this option, and
if code in a DLL is compiled with `/Zc:dllexportInlines-`, the code using the
DLL must be compiled in the same way so that it doesn't attempt to dllimport
the inline member functions. The reverse scenario should generally work though:
a DLL compiled without this flag (such as a system library compiled with Visual
C++) can be referenced from code compiled using the flag, meaning that the
referencing code will use the inline definitions instead of importing them from
the DLL.

Also note that like when using `-fvisibility-inlines-hidden`, the address of
`S::foo()` will be different inside and outside the DLL, breaking the C/C++
standard requirement that functions have a unique address.

The flag does not apply to explicit class template instantiation definitions or
declarations, as those are typically used to explicitly provide a single
definition in a DLL, (dllexported instantiation definition) or to signal that
the definition is available elsewhere (dllimport instantiation declaration). It
also doesn't apply to inline members with static local variables, to ensure
that the same instance of the variable is used inside and outside the DLL.

Using this flag can cause problems when inline functions that would otherwise
be dllexported refer to internal symbols of a DLL. For example:

```c
void internal();

struct __declspec(dllimport) S {
  void foo() { internal(); }
}
```

Normally, references to `S::foo()` would use the definition in the DLL from
which it was exported, and which presumably also has the definition of
`internal()`. However, when using `/Zc:dllexportInlines-`, the inline
definition of `S::foo()` is used directly, resulting in a link error since
`internal()` is not available. Even worse, if there is an inline definition of
`internal()` containing a static local variable, we will now refer to a
different instance of that variable than in the DLL:

```c
inline int internal() { static int x; return x++; }

struct __declspec(dllimport) S {
  int foo() { return internal(); }
}
```

This could lead to very subtle bugs. Using `-fvisibility-inlines-hidden` can
lead to the same issue. To avoid it in this case, make `S::foo()` or
`internal()` non-inline, or mark them `dllimport/dllexport` explicitly.

#### Finding Clang runtime libraries

clang-cl supports several features that require runtime library support:

- Address Sanitizer (ASan): `-fsanitize=address`
- Undefined Behavior Sanitizer (UBSan): `-fsanitize=undefined`
- Code coverage: `-fprofile-instr-generate -fcoverage-mapping`
- Profile Guided Optimization (PGO): `-fprofile-generate`
- Certain math operations (int128 division) require the builtins library

In order to use these features, the user must link the right runtime libraries
into their program. These libraries are distributed alongside Clang in the
library resource directory. Clang searches for the resource directory by
searching relative to the Clang executable. For example, if LLVM is installed
in `C:\Program Files\LLVM`, then the profile runtime library will be located
at the path
`C:\Program Files\LLVM\lib\clang\11.0.0\lib\windows\clang_rt.profile-x86_64.lib`.

For UBSan, PGO, and coverage, Clang will emit object files that auto-link the
appropriate runtime library, but the user generally needs to help the linker
(whether it is `lld-link.exe` or MSVC `link.exe`) find the library resource
directory. Using the example installation above, this would mean passing
`/LIBPATH:C:\Program Files\LLVM\lib\clang\11.0.0\lib\windows` to the linker.
If the user links the program with the `clang` or `clang-cl` drivers, the
driver will pass this flag for them.

The auto-linking can be disabled with -fno-rtlib-defaultlib. If that flag is
used, pass the complete flag to required libraries as described for ASan below.

If the linker cannot find the appropriate library, it will emit an error like
this:

```
$ clang-cl -c -fsanitize=undefined t.cpp

$ lld-link t.obj -dll
lld-link: error: could not open 'clang_rt.ubsan_standalone-x86_64.lib': no such file or directory
lld-link: error: could not open 'clang_rt.ubsan_standalone_cxx-x86_64.lib': no such file or directory

$ link t.obj -dll -nologo
LINK : fatal error LNK1104: cannot open file 'clang_rt.ubsan_standalone-x86_64.lib'
```

To fix the error, add the appropriate `/libpath:` flag to the link line.

For ASan, as of this writing, the user is also responsible for linking against
the correct ASan libraries.

If the user is using the dynamic CRT (`/MD`), then they should add
`clang_rt.asan_dynamic-x86_64.lib` to the link line as a regular input. For
other architectures, replace x86_64 with the appropriate name here and below.

If the user is using the static CRT (`/MT`), then different runtimes are used
to produce DLLs and EXEs. To link a DLL, pass
`clang_rt.asan_dll_thunk-x86_64.lib`. To link an EXE, pass
`-wholearchive:clang_rt.asan-x86_64.lib`.

#### Windows System Headers and Library Lookup

clang-cl uses a set of different approaches to locate the right system libraries
to link against when building code. The Windows environment uses libraries from
three distinct sources:

1. Windows SDK
2. UCRT (Universal C Runtime)
3. Visual C++ Tools (VCRuntime)

The Windows SDK provides the import libraries and headers required to build
programs against the Windows system packages. Underlying the Windows SDK is the
UCRT, the universal C runtime.

This difference is best illustrated by the various headers that one would find
in the different categories. The WinSDK would contain headers such as
`WinSock2.h` which is part of the Windows API surface, providing the Windows
socketing interfaces for networking. UCRT provides the C library headers,
including e.g. `stdio.h`. Finally, the Visual C++ tools provides the underlying
Visual C++ Runtime headers such as `stdint.h` or `crtdefs.h`.

There are various controls that allow the user control over where clang-cl will
locate these headers. The default behaviour for the Windows SDK and UCRT is as
follows:

1. Consult the command line.

   Anything the user specifies is always given precedence. The following
   extensions are part of the clang-cl toolset:

   - `/winsysroot:`

   The `/winsysroot:` is used as an equivalent to `-sysroot` on Unix
   environments. It allows the control of an alternate location to be treated
   as a system root. When specified, it will be used as the root where the
   `Windows Kits` is located.

   - `/winsdkversion:`
   - `/winsdkdir:`

   If `/winsysroot:` is not specified, the `/winsdkdir:` argument is consulted
   as a location to identify where the Windows SDK is located. Contrary to
   `/winsysroot:`, `/winsdkdir:` is expected to be the complete path rather
   than a root to locate `Windows Kits`.

   The `/winsdkversion:` flag allows the user to specify a version identifier
   for the SDK to prefer. When this is specified, no additional validation is
   performed and this version is preferred. If the version is not specified,
   the highest detected version number will be used.

2. Consult the environment.

   TODO: This is not yet implemented.

   This will consult the environment variables:

   - `WindowsSdkDir`
   - `UCRTVersion`

3. Fallback to the registry.

   If no arguments are used to indicate where the SDK is present, and the
   compiler is running on Windows, the registry is consulted to locate the
   installation.

The Visual C++ Toolset has a slightly more elaborate mechanism for detection.

1. Consult the command line.

   - `/winsysroot:`

   The `/winsysroot:` is used as an equivalent to `-sysroot` on Unix
   environments. It allows the control of an alternate location to be treated
   as a system root. When specified, it will be used as the root where the
   `VC` directory is located.

   - `/vctoolsdir:`
   - `/vctoolsversion:`

   If `/winsysroot:` is not specified, the `/vctoolsdir:` argument is consulted
   as a location to identify where the Visual C++ Tools are located. If
   `/vctoolsversion:` is specified, that version is preferred, otherwise, the
   highest version detected is used.

2. Consult the environment.

   - `/external:[VARIABLE]`

     This specifies a user identified environment variable which is treated as
     a path delimiter (`;`) separated list of paths to map into `-imsvc`
     arguments which are treated as `-isystem`.

   - `INCLUDE` and `EXTERNAL_INCLUDE`

     The path delimiter (`;`) separated list of paths will be mapped to
     `-imsvc` arguments which are treated as `-isystem`.

   - `LIB` (indirectly)

     The linker `link.exe` or `lld-link.exe` will honour the environment
     variable `LIB` which is a path delimiter (`;`) set of paths to consult for
     the import libraries to use when linking the final target.

   The following environment variables will be consulted and used to form paths
   to validate and load content from as appropriate:

   - `VCToolsInstallDir`
   - `VCINSTALLDIR`
   - `Path`

3. Consult `ISetupConfiguration` [Windows Only]

   Assuming that the toolchain is built with `USE_MSVC_SETUP_API` defined and
   is running on Windows, the Visual Studio COM interface `ISetupConfiguration`
   will be used to locate the installation of the MSVC toolset.

4. Fallback to the registry [DEPRECATED]

   The registry information is used to help locate the installation as a final
   fallback. This is only possible for pre-VS2017 installations and is
   considered deprecated.

### Restrictions and Limitations compared to Clang

Strict aliasing (TBAA) is always off by default in clang-cl whereas in clang,
strict aliasing is turned on by default for all optimization levels. For more
details, see `Strict aliasing`.

---
Source: Clang documentation by the LLVM project, https://clang.llvm.org/docs/UsersManual.html. Licence: Apache-2.0 with LLVM exceptions.
