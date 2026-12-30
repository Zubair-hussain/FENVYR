# Enum: Enumerations

Enumerations are used to define sets of integer values and for defining types for such sets of values.
There are two kinds of enumerations, "plain" `enum`s and `class enum`s.

Enumeration rule summary:

* [Enum.1: Prefer enumerations over macros](#renum-macro)
* [Enum.2: Use enumerations to represent sets of related named constants](#renum-set)
* [Enum.3: Prefer `enum class`es over "plain" `enum`s](#renum-class)
* [Enum.4: Define operations on enumerations for safe and simple use](#renum-oper)
* [Enum.5: Don't use `ALL_CAPS` for enumerators](#renum-caps)
* [Enum.6: Avoid unnamed enumerations](#renum-unnamed)
* [Enum.7: Specify the underlying type of an enumeration only when necessary](#renum-underlying)
* [Enum.8: Specify enumerator values only when necessary](#renum-value)

---
Source: C++ Core Guidelines by Bjarne Stroustrup, Herb Sutter and contributors, https://isocpp.github.io/CppCoreGuidelines/CppCoreGuidelines. Licence: their own MIT-style licence, in docs/languages/licences.
