# misc-const-correctness: Limitations

The check does not run on C code.

The check will not analyze templated variables, template functions or variables
that are instantiation dependent. Different instantiations can result
in different `const` correctness properties and in general it is not
possible to find all instantiations of a template. The template might
be used differently in an independent translation unit.

---
Source: clang-tidy by the LLVM project, https://clang.llvm.org/extra/clang-tidy/checks/misc/const-correctness.html. Licence: Apache-2.0 with LLVM exceptions.
