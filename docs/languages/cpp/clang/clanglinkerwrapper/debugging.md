# Clang Linker Wrapper: Debugging

The linker wrapper performs a lot of steps internally, such as input matching,
symbol resolution, and image registration. This makes it difficult to debug in
some scenarios. The behavior of the linker-wrapper is controlled mostly through
metadata, described in [Clang documentation](OffloadingDesign.md).

The individual tool invocations the wrapper performs can be printed with the
`--wrapper-verbose` flag, and the intermediate files they operate on can be
kept with `--save-temps`. When both are enabled the wrapper emits a
self-contained sequence of commands that reproduce its output. The example below
shows the sequence for a single OpenMP image.

```sh
$> clang openmp.c -fopenmp --offload-arch=gfx90a -c
$> clang openmp.o -fopenmp --offload-arch=gfx90a -Wl,--wrapper-verbose -Wl,--save-temps

# 1. Extract each embedded device image from the host object.
llvm-offload-binary openmp.o --image=kind=openmp,triple=amdgcn-amd-amdhsa,arch=gfx90a,file=openmp.gfx90a.o

# 2. Link the extracted image for the device target.
clang --target=amdgcn-amd-amdhsa -mcpu=gfx90a openmp.gfx90a.o -o openmp.gfx90a.img <...>

# 3. Bundle the linked image back into the offloading binary format.
llvm-offload-binary -o openmp.gfx90a.offload --image=file=openmp.gfx90a.img,kind=openmp,triple=amdgcn-amd-amdhsa,arch=gfx90a

# 4. Generate the host runtime registration code for the bundled images.
llvm-offload-wrapper --kind=openmp --triple=x86_64-unknown-linux-gnu -o openmp.wrapper.bc openmp.gfx90a.offload

# 5. Compile the registration code into a host object.
clang --target=x86_64-unknown-linux-gnu -c -fPIC -o openmp.wrapper.o openmp.wrapper.bc

# 6. Link the host objects with the registration code into the executable.
ld.lld openmp.host.o openmp.wrapper.o -o a.out <...>
```

To replace the output of a single stage, edit the relevant intermediate file and
re-run the remaining commands. To bypass the device link entirely and substitute
a pre-built image, use the `--override-image=<kind>=<file>` flag.

---
Source: Clang documentation by the LLVM project, https://clang.llvm.org/docs/ClangLinkerWrapper.html. Licence: Apache-2.0 with LLVM exceptions.
