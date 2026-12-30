# HIP Support: Implementation - Driver

We augment the `clang` driver with the following flags:

- `--hipstdpar` enables algorithm offload, which depending on phase, has the
  following effects:

  - when compiling:

    - `-x hip` gets prepended to enable HIP support;
    - the `AMDGPUToolchain` component checks for the `hipstdpar_lib.hpp`
      forwarding header,
      [rocThrust](https://rocm.docs.amd.com/projects/rocThrust/en/latest/) and
      [rocPrim](https://rocm.docs.amd.com/projects/rocPRIM/en/latest/) in
      their canonical locations, which can be overriden via flags found below;
      if all are found, the forwarding header gets implicitly included,
      otherwise an error listing the missing component is generated;
    - the `LangOpts.HIPStdPar` member is set.

  - when linking:

    - `--hip-link` and `-frtlib-add-rpath` gets appended to enable HIP
      support.

- `--hipstdpar-interpose-alloc` enables the interposition of standard
  allocation / deallocation functions with accelerator aware equivalents; the
  `LangOpts.HIPStdParInterposeAlloc` member is set;

- `--hipstdpar-path=` specifies a non-canonical path for the forwarding
  header; it must point to the folder where the header is located and not to the
  header itself;

- `--hipstdpar-thrust-path=` specifies a non-canonical path for
  [rocThrust](https://rocm.docs.amd.com/projects/rocThrust/en/latest/); it
  must point to the folder where the library is installed / built under a
  `/thrust` subfolder;

- `--hipstdpar-prim-path=` specifies a non-canonical path for
  [rocPrim](https://rocm.docs.amd.com/projects/rocPRIM/en/latest/); it must
  point to the folder where the library is installed / built under a
  `/rocprim` subfolder;

The [--offload-arch](https://llvm.org/docs/AMDGPUUsage.html#amdgpu-processors)
flag can be used to specify the accelerator for which offload code is to be
generated.

---
Source: Clang documentation by the LLVM project, https://clang.llvm.org/docs/HIPSupport.html. Licence: Apache-2.0 with LLVM exceptions.
