# Source-based Code Coverage: Drawbacks and limitations

- Prior to version 2.26, the GNU binutils BFD linker cannot link programs
  compiled with `-fcoverage-mapping` in its `--gc-sections` mode. Possible
  workarounds include disabling `--gc-sections`, upgrading to a newer version
  of BFD, or using the Gold linker.

- Code coverage does not handle unpredictable changes in control flow or stack
  unwinding in the presence of exceptions precisely. Consider the following
  function:

  ```cpp
  int f() {
    may_throw();
    return 0;
  }
  ```

  If the call to `may_throw()` propagates an exception into `f`, the code
  coverage tool may mark the `return` statement as executed even though it is
  not. A call to `longjmp()` can have similar effects.

---
Source: Clang documentation by the LLVM project, https://clang.llvm.org/docs/SourceBasedCodeCoverage.html. Licence: Apache-2.0 with LLVM exceptions.
