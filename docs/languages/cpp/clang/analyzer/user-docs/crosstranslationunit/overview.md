# Cross Translation Unit (CTU) Analysis: Overview

CTU analysis can be used in a variety of ways. The importing of external TU definitions can work with pre-dumped PCH
files or generating the necessary AST structure on-demand, during the analysis of the main TU. Driving the static
analysis can also be implemented in multiple ways. The most direct way is to specify the necessary commandline options
of the Clang frontend manually (and generate the prerequisite dependencies of the specific import method by hand). This
process can be automated by other tools, like [CodeChecker](https://github.com/Ericsson/codechecker) and scan-build-py
(preference for the former).

---
Source: Clang documentation by the LLVM project, https://clang.llvm.org/docs/analyzer/user-docs/CrossTranslationUnit.html. Licence: Apache-2.0 with LLVM exceptions.
