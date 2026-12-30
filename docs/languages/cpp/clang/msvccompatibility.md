# MSVC compatibility

When Clang compiles C++ code for Windows, it attempts to be compatible with
MSVC. There are multiple dimensions to compatibility.

First, Clang attempts to be ABI-compatible, meaning that Clang-compiled code
should be able to link against MSVC-compiled code successfully. However, C++
ABIs are particularly large and complicated, and Clang's support for MSVC's C++
ABI is a work in progress. If you don't require MSVC ABI compatibility or don't
want to use Microsoft's C and C++ runtimes, the mingw32 toolchain might be a
better fit for your project.

Second, Clang implements many MSVC language extensions, such as
`__declspec(dllexport)` and a handful of pragmas. These are typically
controlled by `-fms-extensions`.

Third, MSVC accepts some C++ code that Clang will typically diagnose as
invalid. When these constructs are present in widely included system headers,
Clang attempts to recover and continue compiling the user's program. Most
parsing and semantic compatibility tweaks are controlled by
`-fms-compatibility` and `-fdelayed-template-parsing`, and they are a work
in progress.

Finally, there is `clang-cl`, a driver program for clang that attempts to
be compatible with MSVC's cl.exe.

---
Source: Clang documentation by the LLVM project, https://clang.llvm.org/docs/MSVCCompatibility.html. Licence: Apache-2.0 with LLVM exceptions.
