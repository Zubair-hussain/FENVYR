# OpenCL Support: OpenCL C 3.0 Usage

OpenCL C 3.0 language standard makes most OpenCL C 2.0 features optional. Optional
functionality in OpenCL C 3.0 is indicated with the presence of feature-test macros
(list of feature-test macros is [here](https://www.khronos.org/registry/OpenCL/specs/3.0-unified/html/OpenCL_C.html#features)).
Command-line flag `-cl-ext` can be used to override features supported by a target.

For cases when there is an associated extension for a specific feature (fp64 and 3d image writes)
user should specify both (extension and feature) in command-line flag:

> ```console
> $ clang -cl-std=CL3.0 -cl-ext=+cl_khr_fp64,+__opencl_c_fp64 ...
> $ clang -cl-std=CL3.0 -cl-ext=-cl_khr_fp64,-__opencl_c_fp64 ...
> ```

### OpenCL C 3.0 Implementation Status

The following table provides an overview of features in OpenCL C 3.0 and their
implementation status.

| Category               | Feature                                                           | Status                         | Reviews                                                                              |
| ---------------------- | ----------------------------------------------------------------- | ------------------------------ | ------------------------------------------------------------------------------------ |
| Command line interface | New value for `-cl-std` flag                                      | <span class="good">done</span> | [D88300][D88300]                                                                     |
| Predefined macros      | New version macro                                                 | <span class="good">done</span> | [D88300][D88300]                                                                     |
| Predefined macros      | Feature macros                                                    | <span class="good">done</span> | [D95776][D95776]                                                                     |
| Feature optionality    | Generic address space                                             | <span class="good">done</span> | [D95778][D95778] and [D103401][D103401]                                              |
| Feature optionality    | Builtin function overloads with generic address space             | <span class="good">done</span> | [D105526][D105526], [D107769][D107769]                                               |
| Feature optionality    | Program scope variables in global memory                          | <span class="good">done</span> | [D103191][D103191]                                                                   |
| Feature optionality    | 3D image writes including builtin functions                       | <span class="good">done</span> | [D106260][D106260] (frontend)                                                        |
| Feature optionality    | read_write images including builtin functions                     | <span class="good">done</span> | [D104915][D104915] (frontend) and [D107539][D107539], [D117899][D117899] (functions) |
| Feature optionality    | C11 atomics memory scopes, ordering and builtin function          | <span class="good">done</span> | [D106111][D106111], [D119420][D119420]                                               |
| Feature optionality    | Blocks and Device-side kernel enqueue including builtin functions | <span class="good">done</span> | [D115640][D115640], [D118605][D118605]                                               |
| Feature optionality    | Pipes including builtin functions                                 | <span class="good">done</span> | [D107154][D107154] (frontend) and [D105858][D105858] (functions)                     |
| Feature optionality    | Work group collective builtin functions                           | <span class="good">done</span> | [D105858][D105858]                                                                   |
| Feature optionality    | Image types and builtin functions                                 | <span class="good">done</span> | [D103911][D103911] (frontend) and [D107539][D107539] (functions)                     |
| Feature optionality    | Double precision floating point type                              | <span class="good">done</span> | [D96524][D96524]                                                                     |
| New functionality      | RGBA vector components                                            | <span class="good">done</span> | [D99969][D99969]                                                                     |
| New functionality      | Subgroup functions                                                | <span class="good">done</span> | [D105858][D105858], [D118999][D118999]                                               |
| New functionality      | Atomic mem scopes: subgroup, all devices including functions      | <span class="good">done</span> | [D103241][D103241]                                                                   |

[D88300]: https://reviews.llvm.org/D88300
[D95776]: https://reviews.llvm.org/D95776
[D95778]: https://reviews.llvm.org/D95778
[D103401]: https://reviews.llvm.org/D103401
[D105526]: https://reviews.llvm.org/D105526
[D107769]: https://reviews.llvm.org/D107769
[D103191]: https://reviews.llvm.org/D103191
[D106260]: https://reviews.llvm.org/D106260
[D104915]: https://reviews.llvm.org/D104915
[D107539]: https://reviews.llvm.org/D107539
[D117899]: https://reviews.llvm.org/D117899
[D106111]: https://reviews.llvm.org/D106111
[D119420]: https://reviews.llvm.org/D119420
[D115640]: https://reviews.llvm.org/D115640
[D118605]: https://reviews.llvm.org/D118605
[D107154]: https://reviews.llvm.org/D107154
[D105858]: https://reviews.llvm.org/D105858
[D103911]: https://reviews.llvm.org/D103911
[D96524]: https://reviews.llvm.org/D96524
[D99969]: https://reviews.llvm.org/D99969
[D118999]: https://reviews.llvm.org/D118999
[D103241]: https://reviews.llvm.org/D103241

---
Source: Clang documentation by the LLVM project, https://clang.llvm.org/docs/OpenCLSupport.html. Licence: Apache-2.0 with LLVM exceptions.
