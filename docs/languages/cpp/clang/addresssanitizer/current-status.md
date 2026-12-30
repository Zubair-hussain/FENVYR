# AddressSanitizer: Current Status

AddressSanitizer is fully functional on supported platforms starting from LLVM
3.1. The test suite is integrated into CMake build and can be run with `make
check-asan` command.

The Windows port is functional and is used by Chrome and Firefox, but it is not
as well supported as the other ports.

---
Source: Clang documentation by the LLVM project, https://clang.llvm.org/docs/AddressSanitizer.html. Licence: Apache-2.0 with LLVM exceptions.
