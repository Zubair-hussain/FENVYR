# Function Effect Analysis: Introduction

Clang Function Effect Analysis is a language extension which can warn about "unsafe"
constructs. The feature is currently tailored for the Performance Constraint attributes
`nonblocking` and `nonallocating`; functions with these attributes are verified as not
containing any language constructs or calls to other functions which violate the constraint.
(See `AttributeReference`.)

---
Source: Clang documentation by the LLVM project, https://clang.llvm.org/docs/FunctionEffectAnalysis.html. Licence: Apache-2.0 with LLVM exceptions.
