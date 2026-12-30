# Clang Compiler User's Manual: Target-Specific Features and Limitations

### CPU Architectures Features and Limitations

#### X86

The support for X86 (both 32-bit and 64-bit) is considered stable on
Darwin (macOS), Linux, FreeBSD, and Dragonfly BSD: it has been tested
to correctly compile many large C, C++, Objective-C, and Objective-C++
codebases.

On `x86_64-mingw32`, passing i128(by value) is incompatible with the
Microsoft x64 calling convention. You might need to tweak
`WinX86_64ABIInfo::classify()` in `lib/CodeGen/Targets/X86.cpp`.

For the X86 target, clang supports the `-m16` command line
argument which enables 16-bit code output. This is broadly similar to
using `asm(".code16gcc")` with the GNU toolchain. The generated code
and the ABI remains 32-bit but the assembler emits instructions
appropriate for a CPU running in 16-bit mode, with address-size and
operand-size prefixes to enable 32-bit addressing and operations.

Several micro-architecture levels as specified by the x86-64 psABI are defined.
They are cumulative in the sense that features from previous levels are
implicitly included in later levels.

- `-march=x86-64`: CMOV, CMPXCHG8B, FPU, FXSR, MMX, FXSR, SCE, SSE, SSE2
- `-march=x86-64-v2`: (close to Nehalem) CMPXCHG16B, LAHF-SAHF, POPCNT, SSE3, SSE4.1, SSE4.2, SSSE3
- `-march=x86-64-v3`: (close to Haswell) AVX, AVX2, BMI1, BMI2, F16C, FMA, LZCNT, MOVBE, XSAVE
- `-march=x86-64-v4`: AVX512F, AVX512BW, AVX512CD, AVX512DQ, AVX512VL

[Intel AVX10 ISA](https://cdrdv2.intel.com/v1/dl/getContent/784343) is
a major new vector ISA incorporating the modern vectorization aspects of
Intel AVX-512. This ISA will be supported on all future Intel processors.
Users are supposed to use the new options `-mavx10.N` on these processors
and should not use traditional AVX512 options anymore. The `N` in
`-mavx10.N` represents a continuous integer number starting
from `1`. Current binaries built with AVX512 features can run on Intel AVX10
capable processors without re-compile.

#### ARM

The support for ARM (specifically ARMv6 and ARMv7) is considered stable
on Darwin (iOS): it has been tested to correctly compile many large C,
C++, Objective-C, and Objective-C++ codebases. Clang only supports a
limited number of ARM architectures. It does not yet fully support
ARMv5, for example.

#### PowerPC

The support for PowerPC (especially PowerPC64) is considered stable
on Linux and FreeBSD: it has been tested to correctly compile many
large C and C++ codebases. PowerPC (32bit) is still missing certain
features (e.g. PIC code on ELF platforms).

#### Other platforms

clang currently contains some support for other architectures (e.g. Sparc);
however, significant pieces of code generation are still missing, and they
haven't undergone significant testing.

clang contains limited support for the MSP430 embedded processor, but
both the clang support and the LLVM backend support are highly
experimental.

Other platforms are completely unsupported at the moment. Adding the
minimal support needed for parsing and semantic analysis on a new
platform is quite easy; see `lib/Basic/Targets.cpp` in the clang source
tree. This level of support is also sufficient for conversion to LLVM IR
for simple programs. Proper support for conversion to LLVM IR requires
adding code to `lib/CodeGen/CGCall.cpp` at the moment; this is likely to
change soon, though. Generating assembly requires a suitable LLVM
backend.

### Operating System Features and Limitations

#### Windows

Clang has experimental support for targeting "Cygming" (Cygwin / MinGW)
platforms.

See also `Microsoft Extensions`.

##### Cygwin

Clang works on Cygwin-1.7.

##### MinGW32

Clang works on some mingw32 distributions. Clang assumes directories as
below;

- `C:/mingw/include`
- `C:/mingw/lib`
- `C:/mingw/lib/gcc/mingw32/4.[3-5].0/include/c++`

On MSYS, a few tests might fail.

##### MinGW-w64

For 32-bit (i686-w64-mingw32), and 64-bit (x86_64-w64-mingw32), Clang
assumes as below;

- `GCC versions 4.5.0 to 4.5.3, 4.6.0 to 4.6.2, or 4.7.0 (for the C++ header search path)`
- `some_directory/bin/gcc.exe`
- `some_directory/bin/clang.exe`
- `some_directory/bin/clang++.exe`
- `some_directory/bin/../include/c++/GCC_version`
- `some_directory/bin/../include/c++/GCC_version/x86_64-w64-mingw32`
- `some_directory/bin/../include/c++/GCC_version/i686-w64-mingw32`
- `some_directory/bin/../include/c++/GCC_version/backward`
- `some_directory/bin/../x86_64-w64-mingw32/include`
- `some_directory/bin/../i686-w64-mingw32/include`
- `some_directory/bin/../include`

This directory layout is standard for any toolchain you will find on the
official [MinGW-w64 website](http://mingw-w64.sourceforge.net).

Clang expects the GCC executable "gcc.exe" compiled for
`i686-w64-mingw32` (or `x86_64-w64-mingw32`) to be present on PATH.

[Some tests might fail](https://bugs.llvm.org/show_bug.cgi?id=9072) on
`x86_64-w64-mingw32`.

#### AIX

##### TOC Data Transformation

TOC data transformation is off by default (`-mno-tocdata`).
When `-mtocdata` is specified, the TOC data transformation will be applied to
all suitable variables with static storage duration, including static data
members of classes and block-scope static variables (if not marked as exceptions,
see further below).

Suitable variables must:

- have complete types
- be independently generated (i.e., not placed in a pool)
- be at most as large as a pointer
- not be aligned more strictly than a pointer
- not be structs containing flexible array members
- not have internal linkage
- not have aliases
- not have section attributes
- not be thread local storage

The TOC data transformation results in the variable, not its address,
being placed in the TOC. This eliminates the need to load the address of the
variable from the TOC.

Note:
If the TOC data transformation is applied to a variable whose definition
is imported, the linker will generate fixup code for reading or writing to the
variable.

When multiple toc-data options are used, the last option used has the affect.
For example: `-mno-tocdata=g5,g1 -mtocdata=g1,g2 -mno-tocdata=g2 -mtocdata=g3,g4`
results in `-mtocdata=g1,g3,g4`

Names of variables not having external linkage will be ignored.

**Options:**

**`-mno-tocdata`**

This is the default behaviour. Only variables explicitly specified with
`-mtocdata=` will have the TOC data transformation applied.

**`-mtocdata`**

Apply the TOC data transformation to all suitable variables with static
storage duration (including static data members of classes and block-scope
static variables) that are not explicitly specified with `-mno-tocdata=`.

**`-mno-tocdata=`**

Can be used in conjunction with `-mtocdata` to mark the comma-separated
list of external linkage variables, specified using their mangled names, as
exceptions to `-mtocdata`.

**`-mtocdata=`**

Apply the TOC data transformation to the comma-separated list of external
linkage variables, specified using their mangled names, if they are suitable.
Emit diagnostics for all unsuitable variables specified.

##### Default Visibility Export Mapping

The `-mdefault-visibility-export-mapping=` option can be used to control
mapping of default visibility to an explicit shared object export
(i.e. XCOFF exported visibility). Three values are provided for the option:

- `-mdefault-visibility-export-mapping=none`: no additional export
  information is created for entities with default visibility.
- `-mdefault-visibility-export-mapping=explicit`: mark entities for export
  if they have explicit (e.g. via an attribute) default visibility from the
  source, including RTTI.
- `-mdefault-visibility-export-mapping=all`: set XCOFF exported visibility
  for all entities with default visibility from any source. This gives a
  export behavior similar to ELF platforms where all entities with default
  visibility are exported.

### SPIR-V support

Clang supports generation of SPIR-V conformant to [the OpenCL Environment
Specification](https://www.khronos.org/registry/OpenCL/specs/3.0-unified/html/OpenCL_Env.html).

To generate SPIR-V binaries, Clang uses the in-tree LLVM SPIR-V backend.

Example usage for OpenCL kernel compilation:

```console
$ clang --target=spirv32 -c test.cl
$ clang --target=spirv64 -c test.cl
```

Both invocations of Clang will result in the generation of a SPIR-V binary file
`test.o` for 32 bit and 64 bit respectively. This file can be imported
by an OpenCL driver that support SPIR-V consumption or it can be compiled
further by offline SPIR-V consumer tools.

Converting to SPIR-V produced with the optimization levels other than `-O0` is
currently available as an experimental feature and it is not guaranteed to work
in all cases.

Linking is done using `spirv-link` from [the SPIRV-Tools project](https://github.com/KhronosGroup/SPIRV-Tools#linker). Similar to other external
linkers, Clang will expect `spirv-link` to be installed separately and to be
present in the `PATH` environment variable. Please refer to [the build and
installation instructions](https://github.com/KhronosGroup/SPIRV-Tools#build).

```console
$ clang --target=spirv64 test1.cl test2.cl
```

More information about the SPIR-V target settings and supported versions of SPIR-V
format can be found in [the SPIR-V target guide](https://llvm.org/docs/SPIRVUsage.html).

---
Source: Clang documentation by the LLVM project, https://clang.llvm.org/docs/UsersManual.html. Licence: Apache-2.0 with LLVM exceptions.
