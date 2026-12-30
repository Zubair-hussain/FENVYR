# SafeStack: Design

Please refer to the [Code-Pointer Integrity](https://dslab.epfl.ch/research/cpi/)
project page for more information about the design of the SafeStack and its
related technologies.

### setjmp and exception handling

The [OSDI'14 paper](https://dslab.epfl.ch/pubs/cpi.pdf) mentions that
on Linux the instrumentation pass finds calls to setjmp or functions that
may throw an exception, and inserts required instrumentation at their call
sites. Specifically, the instrumentation pass saves the shadow stack pointer
on the safe stack before the call site, and restores it either after the
call to setjmp or after an exception has been caught. This is implemented
in the function `SafeStack::createStackRestorePoints`.

### Publications

[Code-Pointer Integrity](https://dslab.epfl.ch/pubs/cpi.pdf).
Volodymyr Kuznetsov, Laszlo Szekeres, Mathias Payer, George Candea, R. Sekar, Dawn Song.
USENIX Symposium on Operating Systems Design and Implementation
([OSDI](https://www.usenix.org/conference/osdi14)), Broomfield, CO, October 2014

---
Source: Clang documentation by the LLVM project, https://clang.llvm.org/docs/SafeStack.html. Licence: Apache-2.0 with LLVM exceptions.
