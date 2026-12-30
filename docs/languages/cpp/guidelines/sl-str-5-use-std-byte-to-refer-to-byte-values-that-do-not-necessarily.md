# SL.str.5: Use `std::byte` to refer to byte values that do not necessarily represent characters

##### Reason

Use of `char*` to represent a pointer to something that is not necessarily a character causes confusion
and disables valuable optimizations.

##### Example

    ???

##### Note

C++17

##### Enforcement

???

---
Source: C++ Core Guidelines by Bjarne Stroustrup, Herb Sutter and contributors, https://isocpp.github.io/CppCoreGuidelines/CppCoreGuidelines. Licence: their own MIT-style licence, in docs/languages/licences.
