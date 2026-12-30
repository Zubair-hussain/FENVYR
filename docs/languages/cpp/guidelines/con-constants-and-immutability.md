# Con: Constants and immutability

You can't have a race condition on a constant.
It is easier to reason about a program when many of the objects cannot change their values.
Interfaces that promise "no change" of objects passed as arguments greatly increase readability.

Constant rule summary:

* [Con.1: By default, make objects immutable](#rconst-immutable)
* [Con.2: By default, make member functions `const`](#rconst-fct)
* [Con.3: By default, pass pointers and references to `const`s](#rconst-ref)
* [Con.4: Use `const` to define objects with values that do not change after construction](#rconst-const)
* [Con.5: Use `constexpr` for values that can be computed at compile time](#rconst-constexpr)

---
Source: C++ Core Guidelines by Bjarne Stroustrup, Herb Sutter and contributors, https://isocpp.github.io/CppCoreGuidelines/CppCoreGuidelines. Licence: their own MIT-style licence, in docs/languages/licences.
