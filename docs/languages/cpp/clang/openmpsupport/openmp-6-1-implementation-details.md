# OpenMP Support: OpenMP 6.1 Implementation Details

The following table provides a quick overview of various OpenMP 6.1 features
and their implementation status. Please post on the
[Discourse forums (Runtimes - OpenMP category)] for more
information or if you want to help with the
implementation.

For Fortran, see [Flang OpenMP 6.1 support](https://flang.llvm.org/docs/OpenMPSupport.html#openmp-6-1).

| Feature                                                            | Status              | Reviews                                                                                                  |
| ------------------------------------------------------------------ | ------------------- | -------------------------------------------------------------------------------------------------------- |
| Spatial ICVs and routines for multidimensional execution spaces    | `unclaimed`   |                                                                                                          |
| dims modifier for num_teams, thread_limit, and num_threads clauses | `partial`     | C/C++: @kevinsala ([PR206412][PR206412], [PR208353][PR208353])                                           |
| Resource selection in OMP_PLACES abstract names                    | `unclaimed`   |                                                                                                          |
| Hierarchical place groups in OMP_PLACES                            | `unclaimed`   |                                                                                                          |
| structured operator in OMP_PLACES                                  | `unclaimed`   |                                                                                                          |
| reset/noreset modifier for OMP_PROC_BIND                           | `unclaimed`   |                                                                                                          |
| C++ ::: interpretation in clauses and declare variant              | `unclaimed`   |                                                                                                          |
| Type conversions in atomic structured blocks                       | `unclaimed`   |                                                                                                          |
| depth clause on loop fuse                                          | `partial`     | Parsing only; Sema reports "not supported yet"                                                           |
| fallback argument for need_device_ptr modifier                     | `partial`     | Clang Parsing/Sema: [PR168905][PR168905] [PR169558][PR169558]                                            |
| fallback modifier for use_device_ptr clause                        | `done`        | Clang: @abhinavgaba ([PR170578][PR170578], [PR173931][PR173931]) RT: @abhinavgaba ([PR169603][PR169603]) |
| implicit default-behavior for default and defaultmap clauses       | `unclaimed`   |                                                                                                          |
| reduction_kind clause and noncommutative modifier                  | `unclaimed`   | LLVM clause definition: [PR222745][PR222745]                                                             |
| per-thread modifier for reduction clause                           | `unclaimed`   |                                                                                                          |
| present modifier runtime error for assumed-size arrays             | `unclaimed`   |                                                                                                          |
| attach map-type modifier                                           | `in progress` | C/C++: @abhinavgaba; RT: @abhinavgaba ([PR149036][PR149036], [PR158370][PR158370], [PR210213][PR210213]) |
| dyn_groupprivate clause                                            | `partial`     | C/C++: Host device support missing                                                                       |
| groupprivate-information routines                                  | `unclaimed`   |                                                                                                          |
| vendor trait for device and target_device selector sets            | `unclaimed`   |                                                                                                          |
| shift clause for tile construct                                    | `unclaimed`   | LLVM clause definition: [PR222745][PR222745]                                                             |
| sizes-selector modifier for sizes clause                           | `unclaimed`   |                                                                                                          |
| loop flatten transformation                                        | `partial`     | C/C++: @loopacino ([PR206977][PR206977]); non-rectangular loops are not supported yet                    |
| depth clause on loop flatten                                       | `done`        | C/C++: @loopacino                                                                                        |
| relaxed prescriptiveness for num_threads, grainsize, num_tasks     | `unclaimed`   |                                                                                                          |
| prescriptiveness modifier for thread_limit clause                  | `unclaimed`   |                                                                                                          |
| message clause on target and teams constructs                      | `unclaimed`   |                                                                                                          |
| scaled modifier for simdlen clause                                 | `unclaimed`   |                                                                                                          |
| Removed first-chunk restriction for schedule simd modifier         | `unclaimed`   |                                                                                                          |
| Narrowed new_chunk_size for static schedule                        | `unclaimed`   |                                                                                                          |
| taskwait as explicit-task-generating construct                     | `unclaimed`   |                                                                                                          |
| taskwait dependences for child tasks of exporting tasks            | `unclaimed`   |                                                                                                          |
| depobj and loc modifiers for depend clause                         | `unclaimed`   |                                                                                                          |
| omp_default_device predefined identifier                           | `unclaimed`   |                                                                                                          |
| omp::allocator::user_mem class template                            | `unclaimed`   |                                                                                                          |
| OMPT type definitions available in omp-tools.h                     | `unclaimed`   |                                                                                                          |
| omp_get_filtered_devices and omp_get_device_distances              | `unclaimed`   |                                                                                                          |
| Clarified omp_target_is_accessible return value                    | `unclaimed`   |                                                                                                          |
| OMPT: set_selective_callback entry point                           | `unclaimed`   |                                                                                                          |
| OMPT: get_uid_from_device entry point                              | `unclaimed`   |                                                                                                          |

---
Source: Clang documentation by the LLVM project, https://clang.llvm.org/docs/OpenMPSupport.html. Licence: Apache-2.0 with LLVM exceptions.
