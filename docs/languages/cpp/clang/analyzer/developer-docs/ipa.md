# Inlining

There are several options that control which calls the analyzer will consider for
inlining. The major one is `-analyzer-config ipa`:

- `analyzer-config ipa=none` - All inlining is disabled. This is the only mode
  available in LLVM 3.1 and earlier and in Xcode 4.3 and earlier.
- `analyzer-config ipa=basic-inlining` - Turns on inlining for C functions, C++
  : static member functions, and blocks -- essentially, the calls that behave
    like simple C function calls. This is essentially the mode used in
    Xcode 4.4.
- `analyzer-config ipa=inlining` - Turns on inlining when we can confidently find
  : the function/method body corresponding to the call. (C functions, static
    functions, devirtualized C++ methods, Objective-C class methods, Objective-C
    instance methods when ExprEngine is confident about the dynamic type of the
    instance).
- `analyzer-config ipa=dynamic` - Inline instance methods for which the type is
  : determined at runtime and we are not 100% sure that our type info is
    correct. For virtual calls, inline the most plausible definition.
- `analyzer-config ipa=dynamic-bifurcate` - Same as -analyzer-config ipa=dynamic,
  : but the path is split. We inline on one branch and do not inline on the
    other. This mode does not drop the coverage in cases when the parent class
    has code that is only exercised when some of its methods are overridden.

Currently, `-analyzer-config ipa=dynamic-bifurcate` is the default mode.

While `-analyzer-config ipa` determines in general how aggressively the analyzer
will try to inline functions, several additional options control which types of
functions can inlined, in an all-or-nothing way. These options use the
analyzer's configuration table, so they are all specified as follows:

> `-analyzer-config OPTION=VALUE`

---
Source: Clang documentation by the LLVM project, https://clang.llvm.org/docs/analyzer/developer-docs/IPA.html. Licence: Apache-2.0 with LLVM exceptions.
