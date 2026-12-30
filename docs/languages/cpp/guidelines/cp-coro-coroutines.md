# CP.coro: Coroutines

This section focuses on uses of coroutines.

Coroutine rule summary:

* [CP.51: Do not use capturing lambdas that are coroutines](#rcoro-capture)
* [CP.52: Do not hold locks or other synchronization primitives across suspension points](#rcoro-locks)
* [CP.53: Parameters to coroutines should not be passed by reference](#rcoro-reference-parameters)

---
Source: C++ Core Guidelines by Bjarne Stroustrup, Herb Sutter and contributors, https://isocpp.github.io/CppCoreGuidelines/CppCoreGuidelines. Licence: their own MIT-style licence, in docs/languages/licences.
