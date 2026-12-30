# HIP Support: Implementation - General View

We built support for Algorithm Offload support atop the pre-existing HIP
infrastructure. More specifically, when one requests offload via `--hipstdpar`,
compilation is switched to HIP compilation, as if `-x hip` was specified.
Similarly, linking is also switched to HIP linking, as if `--hip-link` was
specified. Note that these are implicit, and one should not assume that any
interop with HIP specific language constructs is available e.g. `__device__`
annotations are neither necessary nor guaranteed to work.

Since there are no language restriction mechanisms in place, it is necessary to
relax HIP language specific semantic checks performed by the FE; they would
identify otherwise valid, offloadable code, as invalid HIP code. Given that we
know that the user intended only for certain algorithms to be offloaded, and
encoded this by specifying the `parallel_unsequenced_policy`, we rely on a
pass over IR to clean up any and all code that was not "meant" for offload. If
requested, allocation interposition is also handled via a separate pass over IR.

To interface with the client HIP runtime, and to forward offloaded algorithm
invocations to the corresponding accelerator specific library implementation, an
implementation detail forwarding header is implicitly included by the driver,
when compiling with `--hipstdpar`. In what follows, we will delve into each
component that contributes to implementing Algorithm Offload support.

---
Source: Clang documentation by the LLVM project, https://clang.llvm.org/docs/HIPSupport.html. Licence: Apache-2.0 with LLVM exceptions.
