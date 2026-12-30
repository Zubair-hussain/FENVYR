# HIP Support: Example Usage

To compile a HIP program, use the following command:

```shell
clang++ -c --offload-arch=gfx906 -xhip sample.cpp -o sample.o
```

The `-xhip` option indicates that the source is a HIP program. If the file has a `.hip` extension,
Clang will automatically recognize it as a HIP program:

```shell
clang++ -c --offload-arch=gfx906 sample.hip -o sample.o
```

To link a HIP program, use this command:

```shell
clang++ --hip-link --offload-arch=gfx906 sample.o -o sample
```

In the above command, the `--hip-link` flag instructs Clang to link the HIP runtime library. However,
the use of this flag is unnecessary if a HIP input file is already present in your program.

For convenience, Clang also supports compiling and linking in a single step:

```shell
clang++ --offload-arch=gfx906 -xhip sample.cpp -o sample
```

In the above commands, `gfx906` is the GPU architecture that the code is being compiled for. The supported GPU
architectures can be found in the [AMDGPU Processor Table](https://llvm.org/docs/AMDGPUUsage.html#processors).
Alternatively, you can use the `amdgpu-arch` tool that comes with Clang to list the GPU architecture on your system:

```shell
amdgpu-arch
```

You can use `--offload-arch=native` to automatically detect the GPU architectures on your system:

```shell
clang++ --offload-arch=native -xhip sample.cpp -o sample
```

---
Source: Clang documentation by the LLVM project, https://clang.llvm.org/docs/HIPSupport.html. Licence: Apache-2.0 with LLVM exceptions.
