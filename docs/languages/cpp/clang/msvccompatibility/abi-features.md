# MSVC compatibility: ABI features

The status of major ABI-impacting C++ features:

- Record layout: `Complete`. We've tested this with a fuzzer and have
  fixed all known bugs.
- Class inheritance: `Mostly complete`. This covers all of the standard
  OO features you would expect: virtual method inheritance, multiple
  inheritance, and virtual inheritance. Every so often we uncover a bug where
  our tables are incompatible, but this is pretty well in hand. This feature
  has also been fuzz tested.
- Name mangling: `Ongoing`. Every new C++ feature generally needs its own
  mangling. For example, member pointer template arguments have an interesting
  and distinct mangling. Fortunately, incorrect manglings usually do not result
  in runtime errors. Non-inline functions with incorrect manglings usually
  result in link errors, which are relatively easy to diagnose. Incorrect
  manglings for inline functions and templates result in multiple copies in the
  final image. The C++ standard requires that those addresses be equal, but few
  programs rely on this.
- Member pointers: `Mostly complete`. Standard C++ member pointers are
  fully implemented and should be ABI compatible. Both [#pragma
  pointers_to_members][#pragma pointers_to_members] and the [/vm] flags are supported. However, MSVC
  supports an extension to allow creating a [pointer to a member of a virtual
  base class][pointer to a member of a virtual base class]. Clang does not yet support this.

* Debug info: `Mostly complete`. Clang emits relatively complete CodeView
  debug information if `/Z7` or `/Zi` is passed. Microsoft's link.exe will
  transform the CodeView debug information into a PDB that works in Windows
  debuggers and other tools that consume PDB files like ETW. Work to teach lld
  about CodeView and PDBs is ongoing.
* RTTI: `Complete`. Generation of RTTI data structures has been
  finished, along with support for the `/GR` flag.
* C++ Exceptions: `Mostly complete`. Support for
  C++ exceptions (`try` / `catch` / `throw`) have been implemented for
  x86 and x64. Our implementation has been well tested but we still get the
  odd bug report now and again.
  C++ exception specifications are ignored, but this is [consistent with Visual
  C++][consistent with visual c++].

- Asynchronous Exceptions (SEH): `Partial`.
  Structured exceptions (`__try` / `__except` / `__finally`) mostly
  work on x86 and x64.
  LLVM does not model asynchronous exceptions, so it is currently impossible to
  catch an asynchronous exception generated in the same frame as the catching
  `__try`.
- Thread-safe initialization of local statics: `Complete`. MSVC 2015
  added support for thread-safe initialization of such variables by taking an
  ABI break.
  We are ABI compatible with both the MSVC 2013 and 2015 ABI for static local
  variables.
- Lambdas: `Mostly complete`. Clang is compatible with Microsoft's
  implementation of lambdas except for providing overloads for conversion to
  function pointer for different calling conventions. However, Microsoft's
  extension is non-conforming.

---
Source: Clang documentation by the LLVM project, https://clang.llvm.org/docs/MSVCCompatibility.html. Licence: Apache-2.0 with LLVM exceptions.
