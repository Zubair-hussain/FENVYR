# bugprone-spuriously-wake-up-functions

Finds `cnd_wait`, `cnd_timedwait`, `wait`, `wait_for`, or
`wait_until` function calls when the function is not invoked from a loop
that checks whether a condition predicate holds or the function has a
condition parameter.

```cpp
if (condition_predicate) {
    condition.wait(lk);
}
```

```c
if (condition_predicate) {
    if (thrd_success != cnd_wait(&condition, &lock)) {
    }
}
```

This check corresponds to the CERT C++ Coding Standard rule
[CON54-CPP. Wrap functions that can spuriously wake up in a loop](https://cmu-sei.github.io/secure-coding-standards/sei-cert-cpp-coding-standard/rules/concurrency-con/con54-cpp/).
and CERT C Coding Standard rule
[CON36-C. Wrap functions that can spuriously wake up in a loop](https://cmu-sei.github.io/secure-coding-standards/sei-cert-c-coding-standard/rules/concurrency-con/con36-c/).

---
Source: clang-tidy by the LLVM project, https://clang.llvm.org/extra/clang-tidy/checks/bugprone/spuriously-wake-up-functions.html. Licence: Apache-2.0 with LLVM exceptions.
