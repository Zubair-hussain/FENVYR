# OpenMP Support: OpenMP 5.2 Implementation Details

The following table provides a quick overview of various OpenMP 5.2 features
and their implementation status. Please post on the
[Discourse forums (Runtimes - OpenMP category)] for more
information or if you want to help with the
implementation.

For Fortran, see [Flang OpenMP 5.2 support](https://flang.llvm.org/docs/OpenMPSupport.html#openmp-5-2).

| Feature                                                 | Status            | Reviews                                                        |
| ------------------------------------------------------- | ----------------- | -------------------------------------------------------------- |
| omp_in_explicit_task()                                  | `done`      | [D120671][D120671]                                             |
| semantics of explicit_task_var and implicit_task_var    | `unclaimed` |                                                                |
| ompx sentinel for C/C++ directive extensions            | `unclaimed` |                                                                |
| ompx prefix for clause extensions                       | `unclaimed` |                                                                |
| if clause on teams construct                            | `unclaimed` |                                                                |
| step modifier added                                     | `unclaimed` |                                                                |
| declare mapper: Add iterator modifier on map clause     | `unclaimed` |                                                                |
| declare mapper: Add present modifier on map clause      | `unclaimed` |                                                                |
| Add otherwise clause to metadirectives                  | `unclaimed` |                                                                |
| doacross clause with support for omp_cur_iteration      | `unclaimed` | RT: host `__kmpc_doacross_*` exists; no device-runtime support |
| implicit map type for target enter/exit data            | `unclaimed` |                                                                |
| work OMPT type for work-sharing loop constructs         | `done`      | [PR189347][PR189347], [PR97429][PR97429]                       |
| extend ompt_dispatch_t for new enum values              | `done`      | [D122107][D122107]                                             |
| allocate and firstprivate on scope directive            | `unclaimed` |                                                                |
| Change loop consistency for order clause                | `unclaimed` |                                                                |
| Add memspace and traits modifiers to uses_allocators    | `unclaimed` |                                                                |
| Keep original base pointer on map w/o matched candidate | `partial`   | [PR174659][PR174659]                                           |

---
Source: Clang documentation by the LLVM project, https://clang.llvm.org/docs/OpenMPSupport.html. Licence: Apache-2.0 with LLVM exceptions.
