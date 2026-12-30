# misc-non-private-member-variables-in-classes

`cppcoreguidelines-non-private-member-variables-in-classes` redirects here
as an alias for this check.

Finds classes that contain non-static data members in addition to user-declared
non-static member functions and diagnose all data members declared with a
non-`public` access specifier. The data members should be declared as
`private` and accessed through member functions instead of exposed to derived
classes or class consumers.

## Options

**`IgnoreClassesWithAllMemberVariablesBeingPublic`**

When `true`, allows to completely ignore classes if **all** the member
variables in that class declared with a `public` access specifier.
Default is `false`.

**`IgnorePublicMemberVariables`**

When `true`, allows to ignore (not diagnose) **all** the member variables
declared with a `public` access specifier. Default is `false`.

---
Source: clang-tidy by the LLVM project, https://clang.llvm.org/extra/clang-tidy/checks/misc/non-private-member-variables-in-classes.html. Licence: Apache-2.0 with LLVM exceptions.
