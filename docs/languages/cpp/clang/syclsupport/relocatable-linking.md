# SYCL Compiler and Runtime architecture design: Relocatable linking

With `-r`, clang links the SYCL device code embedded in the input object files
and merges those object files into one. That object file also contains the code
that registers the device code with the SYCL runtime, so any host linker can
link it later, also from a static library.

```console
clang++ -fsycl -c a.cpp b.cpp
clang++ -fsycl -r a.o b.o -o ab.o
clang++ -c main.cpp
clang++ main.o ab.o -L<libsycl dir> -lLLVMSYCL -o app
```

Without `-fsycl`, use `--offload-link -r`. Relocatable linking is not
supported for Windows (COFF) targets. See `OffloadingDesign` for details.

---
Source: Clang documentation by the LLVM project, https://clang.llvm.org/docs/SYCLSupport.html. Licence: Apache-2.0 with LLVM exceptions.
