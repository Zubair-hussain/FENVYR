# Cross-compilation using Clang: General Cross-Compilation Options in Clang

### Target Triple

The basic option is to define the target architecture. For that, use
`-target <triple>`. If you don't specify the target, CPU names won't
match (since Clang assumes the host triple), and the compilation will
go ahead, creating code for the host platform, which will break later
on when assembling or linking.

The triple has the general format `<arch><sub>-<vendor>-<sys>-<env>`, where:
: - `arch` = `x86_64`, `i386`, `arm`, `thumb`, `mips`, etc.
  - `sub` = for ex. on ARM: `v5`, `v6m`, `v7a`, `v7m`, etc.
  - `vendor` = `pc`, `apple`, `nvidia`, `ibm`, etc.
  - `sys` = `none`, `linux`, `win32`, `darwin`, `cuda`, etc.
  - `env` = `eabi`, `gnu`, `android`, `macho`, `elf`, etc.

The sub-architecture options are available for their own architectures,
of course, so "x86v7a" doesn't make sense. The vendor needs to be
specified only if there's a relevant change, for instance between PC
and Apple. Most of the time it can be omitted (and Unknown)
will be assumed, which sets the defaults for the specified architecture.
The system name is generally the OS (linux, darwin), but could be special
like the bare-metal "none".

When a parameter is not important, it can be omitted, or you can
choose `unknown` and the defaults will be used. If you choose a parameter
that Clang doesn't know, like `blerg`, it'll ignore and assume
`unknown`, which is not always desired, so be careful.

Finally, the env (environment) option is something that will pick default
CPU/FPU, define the specific behaviour of your code (PCS, extensions),
and also choose the correct library calls, etc.

### CPU, FPU, ABI

Once your target is specified, it's time to pick the hardware you'll
be compiling to. For every architecture, a default set of CPU/FPU/ABI
will be chosen, so you'll almost always have to change it via flags.

Typical flags include:
: - `-mcpu=<cpu-name>`, like x86-64, swift, cortex-a15
  - `-mfpu=<fpu-name>`, like SSE3, NEON, controlling the FP unit available
  - `-mfloat-abi=<fabi>`, like soft, hard, controlling which registers
    to use for floating-point

The default is normally the common denominator, so that Clang doesn't
generate code that breaks. But that also means you won't get the best
code for your specific hardware, which may mean orders of magnitude
slower than you expect.

For example, if your target is `arm-none-eabi`, the default CPU will
be `arm7tdmi` using soft float, which is extremely slow on modern cores,
whereas if your triple is `armv7a-none-eabi`, it'll be Cortex-A8 with
NEON, but still using soft-float, which is much better, but still not
great.

### Toolchain Options

There are three main options to control access to your cross-compiler:
`--sysroot`, `-I`, and `-L`. The two last ones are well known,
but they're particularly important for additional libraries
and headers that are specific to your target.

There are two main ways to have a cross-compiler:

1. When you have extracted your cross-compiler from a zip file into
   a directory, you have to use `--sysroot=<path>`. The path is the
   root directory where you have unpacked your file, and Clang will
   look for the directories `bin`, `lib`, `include` in there.

   In this case, your setup should be pretty much done (if no
   additional headers or libraries are needed), as Clang will find
   all binaries it needs (assembler, linker, etc) in there.

2. When you have installed via a package manager (modern Linux
   distributions have cross-compiler packages available), make
   sure the target triple you set is *also* the prefix of your
   cross-compiler toolchain.

   In this case, Clang will find the other binaries (assembler,
   linker), but not always where the target headers and libraries
   are. People add system-specific clues to Clang often, but as
   things change, it's more likely that it won't find than the
   other way around.

   So, here, you'll be a lot safer if you specify the include/library
   directories manually (via `-I` and `-L`).

---
Source: Clang documentation by the LLVM project, https://clang.llvm.org/docs/CrossCompilation.html. Licence: Apache-2.0 with LLVM exceptions.
