# SYCL Compiler and Runtime architecture design: Predefined Macros

| Macro | Description |
| --- | --- |
| `__CLANG_RDC__` | Defined when Clang is compiling code in Relocatable Device Code (RDC) mode. RDC is necessary for linking device code across translation units. It is enabled by default for SYCL and can be disabled with the `-fno-gpu-rdc` compiler option. |

---
Source: Clang documentation by the LLVM project, https://clang.llvm.org/docs/SYCLSupport.html. Licence: Apache-2.0 with LLVM exceptions.
