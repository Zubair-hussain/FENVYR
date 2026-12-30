# modernize-loop-convert: Reverse Iterator Support

The converter is also capable of transforming iterator loops which use
`rbegin` and `rend` for looping backwards over a container. Out of the box
this will automatically happen in C++20 mode using the `ranges` library,
however the check can be configured to work without C++20 by specifying a
function to reverse a range and optionally the header file where that function
lives.

---
Source: clang-tidy by the LLVM project, https://clang.llvm.org/extra/clang-tidy/checks/modernize/loop-convert.html. Licence: Apache-2.0 with LLVM exceptions.
