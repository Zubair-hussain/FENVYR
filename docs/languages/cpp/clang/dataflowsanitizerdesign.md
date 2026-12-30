# DataFlowSanitizer Design Document

This document sets out the design for DataFlowSanitizer, a general
dynamic data flow analysis. Unlike other Sanitizer tools, this tool is
not designed to detect a specific class of bugs on its own. Instead,
it provides a generic dynamic data flow analysis framework to be used
by clients to help detect application-specific issues within their
own code.

DataFlowSanitizer is a program instrumentation which can associate
a number of taint labels with any data stored in any memory region
accessible by the program. The analysis is dynamic, which means that
it operates on a running program, and tracks how the labels propagate
through that program.

---
Source: Clang documentation by the LLVM project, https://clang.llvm.org/docs/DataFlowSanitizerDesign.html. Licence: Apache-2.0 with LLVM exceptions.
