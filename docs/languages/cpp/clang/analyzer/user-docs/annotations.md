# Source Annotations

The Clang frontend supports several source-level annotations in the form of
[GCC-style attributes](https://gcc.gnu.org/onlinedocs/gcc/Attribute-Syntax.html)
and pragmas that can help make using the Clang Static Analyzer more useful.
These annotations can both help suppress false positives as well as enhance the
analyzer's ability to find bugs.

This page gives a practical overview of such annotations. For more technical
specifics regarding Clang-specific annotations please see the Clang's list of
[language extensions](../../LanguageExtensions.md).
Details of "standard" GCC attributes (that Clang also supports) can
be found in the [GCC manual](https://gcc.gnu.org/onlinedocs/gcc/), with the
majority of the relevant attributes being in the section on
[function attributes](https://gcc.gnu.org/onlinedocs/gcc/Function-Attributes.html).

Note that attributes that are labeled **Clang-specific** are not
recognized by GCC. Their use can be conditioned using preprocessor macros
(examples included on this page).

---
Source: Clang documentation by the LLVM project, https://clang.llvm.org/docs/analyzer/user-docs/Annotations.html. Licence: Apache-2.0 with LLVM exceptions.
