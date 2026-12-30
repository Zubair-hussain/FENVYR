# google-global-names-in-headers

Flag global namespace pollution in header files. Right now it only triggers on
`using` declarations and directives.

The relevant style guide section is
<https://google.github.io/styleguide/cppguide.html#Namespaces>.

---
Source: clang-tidy by the LLVM project, https://clang.llvm.org/extra/clang-tidy/checks/google/global-names-in-headers.html. Licence: Apache-2.0 with LLVM exceptions.
