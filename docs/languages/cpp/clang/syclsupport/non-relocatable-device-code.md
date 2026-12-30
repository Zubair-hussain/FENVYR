# SYCL Compiler and Runtime architecture design: Non-relocatable device code

By default, SYCL device code is compiled in Relocatable Device Code (RDC) mode:
the device code of all translation units is linked together when the
executable or shared library is linked. With `-fno-gpu-rdc`, the device code of
each translation unit is instead compiled and finalized into device images at
compile time. The device images are embedded into the host object file, which
also registers them with the SYCL runtime, so no device code linking is done
when the program is linked.

```console
clang++ -fsycl -fno-gpu-rdc -c a.cpp b.cpp
clang++ -fsycl a.o b.o -o app
```

The `-fsycl` option passed to the link stage in the example above is needed only to
provide SYCL header paths and the SYCL runtime library for linking.

In this mode, device code can only call `SYCL_EXTERNAL` functions that are
defined in the same translation unit, and `__CLANG_RDC__` is not defined.
`-fno-gpu-rdc` is not supported with multiple SYCL offload targets currently.

---
Source: Clang documentation by the LLVM project, https://clang.llvm.org/docs/SYCLSupport.html. Licence: Apache-2.0 with LLVM exceptions.
