# SF: Source files

Distinguish between declarations (used as interfaces) and definitions (used as implementations).
Use header files to represent interfaces and to emphasize logical structure.

Source file rule summary:

* [SF.1: Use a `.cpp` suffix for code files and `.h` for interface files if your project doesn't already follow another convention](#rs-file-suffix)
* [SF.2: A header file must not contain object definitions or non-inline function definitions](#rs-inline)
* [SF.3: Use header files for all declarations used in multiple source files](#rs-declaration-header)
* [SF.4: Include header files before other declarations in a file](#rs-include-order)
* [SF.5: A `.cpp` file must include the header file(s) that defines its interface](#rs-consistency)
* [SF.6: Use `using namespace` directives for transition, for foundation libraries (such as `std`), or within a local scope (only)](#rs-using)
* [SF.7: Don't write `using namespace` at global scope in a header file](#rs-using-directive)
* [SF.8: Use `#include` guards for all header files](#rs-guards)
* [SF.9: Avoid cyclic dependencies among source files](#rs-cycles)
* [SF.10: Avoid dependencies on implicitly `#include`d names](#rs-implicit)
* [SF.11: Header files should be self-contained](#rs-contained)
* [SF.12: Prefer the quoted form of `#include` for files relative to the including file and the angle bracket form everywhere else](#rs-incform)
* [SF.13: Use portable header identifiers in `#include` statements](#rs-portable-header-id)

* [SF.20: Use `namespace`s to express logical structure](#rs-namespace)
* [SF.21: Don't use an unnamed (anonymous) namespace in a header](#rs-unnamed)
* [SF.22: Use an unnamed (anonymous) namespace for all internal/non-exported entities](#rs-unnamed2)

---
Source: C++ Core Guidelines by Bjarne Stroustrup, Herb Sutter and contributors, https://isocpp.github.io/CppCoreGuidelines/CppCoreGuidelines. Licence: their own MIT-style licence, in docs/languages/licences.
