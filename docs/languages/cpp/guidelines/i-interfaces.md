# I: Interfaces

An interface is a contract between two parts of a program. Precisely stating what is expected of a supplier of a service and a user of that service is essential.
Having good (easy-to-understand, encouraging efficient use, not error-prone, supporting testing, etc.) interfaces is probably the most important single aspect of code organization.

Interface rule summary:

* [I.1: Make interfaces explicit](#ri-explicit)
* [I.2: Avoid non-`const` global variables](#ri-global)
* [I.3: Avoid singletons](#ri-singleton)
* [I.4: Make interfaces precisely and strongly typed](#ri-typed)
* [I.5: State preconditions (if any)](#ri-pre)
* [I.6: Prefer `Expects()` for expressing preconditions](#ri-expects)
* [I.7: State postconditions](#ri-post)
* [I.8: Prefer `Ensures()` for expressing postconditions](#ri-ensures)
* [I.9: If an interface is a template, document its parameters using concepts](#ri-concepts)
* [I.10: Use exceptions to signal a failure to perform a required task](#ri-except)
* [I.11: Never transfer ownership by a raw pointer (`T*`) or reference (`T&`)](#ri-raw)
* [I.12: Declare a pointer that must not be null as `not_null`](#ri-nullptr)
* [I.13: Do not pass an array as a single pointer](#ri-array)
* [I.22: Avoid complex initialization of global objects](#ri-global-init)
* [I.23: Keep the number of function arguments low](#ri-nargs)
* [I.24: Avoid adjacent parameters that can be invoked by the same arguments in either order with different meaning](#ri-unrelated)
* [I.25: Prefer empty abstract classes as interfaces to class hierarchies](#ri-abstract)
* [I.26: If you want a cross-compiler ABI, use a C-style subset](#ri-abi)
* [I.27: For stable library ABI, consider the Pimpl idiom](#ri-pimpl)
* [I.30: Encapsulate rule violations](#ri-encapsulate)

**See also**:

* [F: Functions](#s-functions)
* [C.concrete: Concrete types](#ss-concrete)
* [C.hier: Class hierarchies](#ss-hier)
* [C.over: Overloading and overloaded operators](#ss-overload)
* [C.con: Containers and other resource handles](#ss-containers)
* [E: Error handling](#s-errors)
* [T: Templates and generic programming](#s-templates)

---
Source: C++ Core Guidelines by Bjarne Stroustrup, Herb Sutter and contributors, https://isocpp.github.io/CppCoreGuidelines/CppCoreGuidelines. Licence: their own MIT-style licence, in docs/languages/licences.
