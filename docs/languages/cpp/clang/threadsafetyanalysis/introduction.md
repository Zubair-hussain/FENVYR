# Thread Safety Analysis: Introduction

Clang Thread Safety Analysis is a C++ language extension which warns about
potential race conditions in code. The analysis is completely static (i.e.
compile-time); there is no run-time overhead. The analysis is still
under active development, but it is mature enough to be deployed in an
industrial setting. It is being developed by Google, in collaboration with
CERT/SEI, and is used extensively in Google's internal code base.

Thread safety analysis works very much like a type system for multi-threaded
programs. In addition to declaring the *type* of data (e.g. `int`, `float`,
etc.), the programmer can (optionally) declare how access to that data is
controlled in a multi-threaded environment. For example, if `foo` is
*guarded by* the mutex `mu`, then the analysis will issue a warning whenever
a piece of code reads or writes to `foo` without first locking `mu`.
Similarly, if there are particular routines that should only be called by
the GUI thread, then the analysis will warn if other threads call those
routines.

### Getting Started

```c++
#include "mutex.h"

class BankAccount {
private:
  Mutex mu;
  int   balance GUARDED_BY(mu);

  void depositImpl(int amount) {
    balance += amount;       // WARNING! Cannot write balance without locking mu.
  }

  void withdrawImpl(int amount) REQUIRES(mu) {
    balance -= amount;       // OK. Caller must have locked mu.
  }

public:
  void withdraw(int amount) {
    mu.Lock();
    withdrawImpl(amount);    // OK.  We've locked mu.
  }                          // WARNING!  Failed to unlock mu.

  void transferFrom(BankAccount& b, int amount) {
    mu.Lock();
    b.withdrawImpl(amount);  // WARNING!  Calling withdrawImpl() requires locking b.mu.
    depositImpl(amount);     // OK.  depositImpl() has no requirements.
    mu.Unlock();
  }
};
```

This example demonstrates the basic concepts behind the analysis. The
`GUARDED_BY` attribute declares that a thread must lock `mu` before it can
read or write to `balance`, thus ensuring that the increment and decrement
operations are atomic. Similarly, `REQUIRES` declares that
the calling thread must lock `mu` before calling `withdrawImpl`.
Because the caller is assumed to have locked `mu`, it is safe to modify
`balance` within the body of the method.

The `depositImpl()` method does not have `REQUIRES`, so the
analysis issues a warning. Thread safety analysis is not inter-procedural, so
caller requirements must be explicitly declared.
There is also a warning in `transferFrom()`, because although the method
locks `this->mu`, it does not lock `b.mu`. The analysis understands
that these are two separate mutexes, in two different objects.

Finally, there is a warning in the `withdraw()` method, because it fails to
unlock `mu`. Every lock must have a corresponding unlock, and the analysis
will detect both double locks, and double unlocks. A function is allowed to
acquire a lock without releasing it, (or vice versa), but it must be annotated
as such (using `ACQUIRE`/`RELEASE`).

### Running The Analysis

To run the analysis, simply compile with the `-Wthread-safety` flag, e.g.

```bash
clang -c -Wthread-safety example.cpp
```

Note that this example assumes the presence of a suitably annotated
`mutexheader` that declares which methods perform locking,
unlocking, and so on.

---
Source: Clang documentation by the LLVM project, https://clang.llvm.org/docs/ThreadSafetyAnalysis.html. Licence: Apache-2.0 with LLVM exceptions.
