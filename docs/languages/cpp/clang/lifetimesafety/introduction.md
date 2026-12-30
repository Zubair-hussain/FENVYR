# Lifetime Safety Analysis: Introduction

Clang Lifetime Safety Analysis is a C and C++ language extension which warns about
potential dangling pointer defects in code. The analysis aims to detect
when a pointer, reference or view type (such as `std::string_view`) refers to an object
that is no longer alive, a condition that leads to use-after-free bugs and
security vulnerabilities. Common examples include pointers to stack variables
that have gone out of scope, pointers to heap objects that have been
freed, fields holding views to stack-allocated objects (dangling-field),
returning pointers/references to stack variables (return stack address) or
iterators into container elements invalidated by container operations (e.g.,
`std::vector::push_back`)

The analysis design is inspired by [Polonius, the Rust borrow checker](https://github.com/rust-lang/polonius),
but adapted to C++ idioms and constraints, such as the lack of exclusivity enforcement (alias-xor-mutability).
Further details on the analysis method can be found in the [RFC on Discourse](https://discourse.llvm.org/t/rfc-intra-procedural-lifetime-analysis-in-clang/86291/).

This is compile-time analysis; there is no run-time overhead.
It tracks pointer validity through intra-procedural data-flow analysis. While it does
not require lifetime annotations to get started, in their absence, the analysis
treats function calls optimistically, assuming no lifetime effects, thereby potentially missing dangling pointer issues. As more functions are annotated
with attributes like [clang::lifetimebound](AttributeReference.md#lifetimebound), [gsl::Owner](AttributeReference.md#owner), and
[gsl::Pointer](AttributeReference.md#pointer), the analysis can see through these lifetime contracts and enforce
lifetime safety at call sites with higher accuracy. This approach supports
gradual adoption in existing codebases.

**Note:** This analysis is designed for bug finding, not verification. It may miss some
lifetime issues and can produce false positives. It does not guarantee the
absence of all lifetime bugs.

### Getting Started

```c++
#include <string>
#include <string_view>

void simple_dangle() {
  std::string_view v;
  {
    std::string s = "hello";
    v = s;  // warning: object whose reference is captured does not live long enough
  }         // note: destroyed here
  std::cout << v; // note: later used here
}
```

This example demonstrates
a basic use-after-scope bug. The `std::string_view` object `v` holds a
reference to `s`, a `std::string`. The lifetime of `s` ends at the end of
the inner block, causing `v` to become a dangling reference.
The analysis flags the assignment `v = s` as defective because `s` is
destroyed while `v` is still alive and points to `s`, and adds a note
to where `v` is used after `s` has been destroyed.

```c
#include <stdio.h>
void simple_dangle() {
  int *ptr = NULL;
  {
    int i = 5;
    ptr = &i;   // warning: local variable 'i' does not live long enough
  }             // note: local variable 'i' is destroyed here
  *ptr = 6;     // note: later used here
}
```

This example demonstrates a simples use-after-scope bug in C. The `ptr` pointer
is set to `NULL` in the outer scope. In the inner scope ptr points to `i`, but
its lifetime ends at the end of the inner block which causes `ptr` to dangle
when it is set to 6.

### Running The Analysis

To run the analysis, compile with the `-Wlifetime-safety-permissive` flag, e.g.

```bash
clang -c -Wlifetime-safety-permissive example.cpp
```

This flag enables a core set of lifetime safety checks. For more fine-grained
control over warnings, see `warning_flags`. The analysis runs for both
C and C++ by default. Use `-fno-lifetime-safety-c` to disable the analysis
for C code.

---
Source: Clang documentation by the LLVM project, https://clang.llvm.org/docs/LifetimeSafety.html. Licence: Apache-2.0 with LLVM exceptions.
