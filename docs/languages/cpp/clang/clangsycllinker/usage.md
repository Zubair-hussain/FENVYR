# Clang SYCL Linker: Usage

This tool can be used with the following options. Several of these options will
be passed down to downstream AOT compilation tools like 'ocloc' and 'opencl-aot'.

```console
OVERVIEW: A utility that wraps around the SYCL device code linking process.
This enables LLVM IR linking, post-linking and code generation for SPIR-V JIT and AOT targets.

USAGE: clang-sycl-linker [options] <input bitcode files>

OPTIONS:
  --arch=<arch>           The device architecture
  --code=<device>         Specify a real device to compile ahead of time for. Can be repeated. Without it, a real --arch is compiled ahead of time and a virtual one is kept for just-in-time compilation.
  --dry-run               Print generated commands without running.
  -help-hidden            Display all available options
  -help                   Display available options (--help-hidden for more)
  -L <dir>                Add <dir> to the library search path
  -l <libname>            Search for library <libname>
  --module-split-mode=<mode>
                          SYCL device code module split mode. Valid values:
                          - 'translation_unit' (default) emits one device image per translation unit that contains at least one entry point;
                          - 'kernel' emits one device image per kernel function;
                          - 'link_unit' emits one device image per linking unit.
  --no-embed-virtual-arch Drop the virtual architecture code from a device image compiled ahead of time for an Intel GPU
  --no-whole-archive      Disable --whole-archive for the following inputs (default state)
  --ocloc-options=<value> Options passed to ocloc for Intel GPU AOT compilation
  --opencl-aot-options=<value>
                          Options passed to opencl-aot for Intel CPU AOT compilation
  -o <path>               Path to file to write output
  --print-linked-module   Print the linked module's IR for testing
  --save-temps            Save intermediate results
  --spirv-dump-device-code=<value>
                          Path to the folder where the tool dumps SPIR-V device code. Other formats aren't dumped.
  --triple=<triple>       The device target triple
  -u <symbol>             Force undefined symbol during linking
  --version               Display the version number and exit
  -v                      Print verbose information
  --whole-archive         Include all archive members in the link
```

---
Source: Clang documentation by the LLVM project, https://clang.llvm.org/docs/ClangSYCLLinker.html. Licence: Apache-2.0 with LLVM exceptions.
