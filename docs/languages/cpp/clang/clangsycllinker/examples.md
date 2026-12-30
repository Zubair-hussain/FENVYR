# Clang SYCL Linker: Examples

### Basic Usage

This tool is intended to be invoked when targeting any of the target offloading
toolchains. When the --sycl-link option is passed to the clang driver, the
driver will invoke the linking job of the target offloading toolchain, which in
turn will invoke this tool. This tool can be used to create one or more fully
linked device images that are ready to be wrapped and linked with host code to
generate the final executable.

```console
clang-sycl-linker --triple=spirv64 --arch=xe-bmg-g21 input.bc -o output.bin
```

### Specifying a virtual architecture and real devices

`--arch` can name a virtual architecture, which several real devices share.
`--code` then names the real devices to compile the device code for ahead of
time.

For example, for an IGCA target, such as `igca_30r`, the device image is
compiled ahead of time for the Intel GPUs given with `--code`, with a single
ocloc call, or, if no `--code` is given, kept as SPIR-V to be compiled just in
time by the runtime:

```console
clang-sycl-linker --triple=spirv64 --arch=igca_30r --code=xe-mtl-u --code=xe-mtl-h input.bc -o output.bin
```

ocloc also embeds the virtual architecture code (SPIR-V) in its output, so that
the device image can be compiled just in time for compatible GPUs not listed in
`--code`; `--no-embed-virtual-arch` drops it (`ocloc -exclude_ir`).

### Linking with Device Libraries

To link device bitcode libraries, first package them into archive files:

```console
# Create device library archives
llvm-ar rc libmath.a sin.bc cos.bc tan.bc
llvm-ar rc libutils.a helper1.bc helper2.bc

# Link with lazy loading (only needed members extracted)
clang-sycl-linker --triple=spirv64 kernel.bc -l math -l utils -L /path/to/libs -o kernel.spv

# Force all members to be included from libmath.a
clang-sycl-linker --triple=spirv64 kernel.bc --whole-archive -l math --no-whole-archive -l utils -L /path/to/libs -o kernel.spv

# Use exact archive filename or absolute path
clang-sycl-linker --triple=spirv64 kernel.bc -l :libmath.a -L /path/to/libs -o kernel.spv
clang-sycl-linker --triple=spirv64 kernel.bc /absolute/path/libmath.a -o kernel.spv
```

---
Source: Clang documentation by the LLVM project, https://clang.llvm.org/docs/ClangSYCLLinker.html. Licence: Apache-2.0 with LLVM exceptions.
