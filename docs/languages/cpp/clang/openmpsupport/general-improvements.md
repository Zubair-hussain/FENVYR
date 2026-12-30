# OpenMP Support: General improvements

- New collapse clause scheme to avoid expensive remainder operations.
  Compute loop index variables after collapsing a loop nest via the
  collapse clause by replacing the expensive remainder operation with
  multiplications and additions.
- When using the collapse clause on a loop nest the default behavior
  is to automatically extend the representation of the loop counter to
  64 bits for the cases where the sizes of the collapsed loops are not
  known at compile time. To prevent this conservative choice and use
  at most 32 bits, compile your program with the
  `-fopenmp-optimistic-collapse`.
- C++20 structured bindings are now supported in OpenMP constructs.
  Bindings from structured binding declarations can be used in data-sharing
  clauses (``private``, ``firstprivate``, ``lastprivate``, ``shared``,
  ``linear``), and in ``map`` clauses for target directives.
  Limitations: tuple-like bindings (using the tuple protocol with ``get<N>()``)
  are not yet supported; conditional lastprivate and reductions are not yet
  supported.
  Important restriction for target regions: if the original variable is
  explicitly mapped (e.g., ``map(tofrom: t)``) but only bindings from it,
  and not the original variable itself, are used in the target region, the
  compiler emits an error. Either use the original variable directly in the
  target region, or map the bindings explicitly instead of the original
  variable.

---
Source: Clang documentation by the LLVM project, https://clang.llvm.org/docs/OpenMPSupport.html. Licence: Apache-2.0 with LLVM exceptions.
