# Matrix Types: Decisions for the Implementation in Clang

This section details decisions taken for the implementation in Clang and is not
part of the draft specification.

The elements of a value of a matrix type are laid out in column-major order
without padding.

To change memory layout to row major use the `-fmatrix-memory-layout` flag.
This flag supports two flag argument values either `column-major` or
`row-major` used like so `-fmatrix-memory-layout=column-major`.\`

We propose to provide a Clang option to override this behavior and allow
contraction of those operations (e.g. *-ffp-contract=matrix*).

TODO: Specify how matrix values are passed to functions.

---
Source: Clang documentation by the LLVM project, https://clang.llvm.org/docs/MatrixTypes.html. Licence: Apache-2.0 with LLVM exceptions.
