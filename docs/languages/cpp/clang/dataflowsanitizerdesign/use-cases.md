# DataFlowSanitizer Design Document: Use Cases

This instrumentation can be used as a tool to help monitor how data
flows from a program's inputs (sources) to its outputs (sinks).
This has applications from a privacy/security perspective in that
one can audit how a sensitive data item is used within a program and
ensure it isn't exiting the program anywhere it shouldn't be.

---
Source: Clang documentation by the LLVM project, https://clang.llvm.org/docs/DataFlowSanitizerDesign.html. Licence: Apache-2.0 with LLVM exceptions.
