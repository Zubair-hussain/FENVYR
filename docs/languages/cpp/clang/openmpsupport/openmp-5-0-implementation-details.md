# OpenMP Support: OpenMP 5.0 Implementation Details

The following table provides a quick overview over various OpenMP 5.0 features
and their implementation status. Please post on the
[Discourse forums (Runtimes - OpenMP category)] for more
information or if you want to help with the
implementation.

| Category          | Feature                                                      | Status                  | Reviews                                                                                               |
| ----------------- | ------------------------------------------------------------ | ----------------------- | ----------------------------------------------------------------------------------------------------- |
| loop              | support != in the canonical loop form                        | `done`            | [D54441][D54441]                                                                                      |
| loop              | #pragma omp loop (directive)                                 | `partial`         | [D145823][D145823] (combined forms)                                                                   |
| loop              | #pragma omp loop bind                                        | `in progress`     | [D144634][D144634] (needs review)                                                                     |
| loop              | collapse imperfectly nested loop                             | `done`            |                                                                                                       |
| loop              | collapse non-rectangular nested loop                         | `done`            |                                                                                                       |
| loop              | C++ range-base for loop                                      | `done`            |                                                                                                       |
| loop              | clause: if for SIMD directives                               | `done`            |                                                                                                       |
| loop              | inclusive scan (matching C++17 PSTL)                         | `done`            |                                                                                                       |
| memory management | memory allocators                                            | `done`            | r341687,r357929                                                                                       |
| memory management | allocate directive and allocate clause                       | `done`            | r355614,r335952                                                                                       |
| OMPD              | OMPD interfaces                                              | `done`            | [D99914][D99914] (Supports only HOST(CPU) and Linux                                                   |
| OMPT              | OMPT interfaces (callback support)                           | `done`            |                                                                                                       |
| thread affinity   | thread affinity                                              | `done`            |                                                                                                       |
| task              | taskloop reduction                                           | `done`            |                                                                                                       |
| task              | task affinity                                                | `unclaimed`       | <https://github.com/jklinkenberg/openmp/tree/task-affinity>                                           |
| task              | clause: depend on the taskwait construct                     | `done`            | [D113540][D113540] (regular codegen only)                                                             |
| task              | depend objects and detachable tasks                          | `done`            |                                                                                                       |
| task              | mutexinoutset dependence-type for tasks                      | `done`            | [D53380][D53380],[D57576][D57576]                                                                     |
| task              | combined taskloop constructs                                 | `done`            |                                                                                                       |
| task              | master taskloop                                              | `done`            |                                                                                                       |
| task              | parallel master taskloop                                     | `done`            |                                                                                                       |
| task              | master taskloop simd                                         | `done`            |                                                                                                       |
| task              | parallel master taskloop simd                                | `done`            |                                                                                                       |
| SIMD              | atomic and simd constructs inside SIMD code                  | `done`            |                                                                                                       |
| SIMD              | SIMD nontemporal                                             | `done`            |                                                                                                       |
| device            | infer target functions from initializers                     | `in progress`     |                                                                                                       |
| device            | infer target variables from initializers                     | `done`            | [D146418][D146418]                                                                                    |
| device            | OMP_TARGET_OFFLOAD environment variable                      | `done`            | [D50522][D50522]                                                                                      |
| device            | support full 'defaultmap' functionality                      | `done`            | [D69204][D69204]                                                                                      |
| device            | device specific functions                                    | `done`            |                                                                                                       |
| device            | clause: device_type                                          | `done`            |                                                                                                       |
| device            | clause: extended device                                      | `done`            |                                                                                                       |
| device            | clause: uses_allocators clause                               | `done`            | [PR157025][PR157025]                                                                                  |
| device            | clause: in_reduction                                         | `in progress`     | r308768                                                                                               |
| device            | omp_get_device_num()                                         | `done`            | [D54342][D54342],[D128347][D128347]                                                                   |
| device            | structure mapping of references                              | `unclaimed`       |                                                                                                       |
| device            | nested target declare                                        | `done`            | [D51378][D51378]                                                                                      |
| device            | implicitly map 'this' (this[:1])                             | `done`            | [D55982][D55982]                                                                                      |
| device            | allow access to the reference count (omp_target_is_present)  | `done`            |                                                                                                       |
| device            | requires directive                                           | `done`            |                                                                                                       |
| device            | clause: unified_shared_memory                                | `done`            | [D52625][D52625],[D52359][D52359]                                                                     |
| device            | clause: unified_address                                      | `partial`         |                                                                                                       |
| device            | clause: reverse_offload                                      | `partial`         | [D52780][D52780],[D155003][D155003]                                                                   |
| device            | clause: atomic_default_mem_order                             | `done`            | [D53513][D53513]                                                                                      |
| device            | clause: dynamic_allocators                                   | `partial`         | [D53079][D53079]                                                                                      |
| device            | user-defined mappers                                         | `done`            | [D56326][D56326],[D58638][D58638],[D58523][D58523],[D58074][D58074],[D60972][D60972],[D59474][D59474] |
| device            | map array-section with implicit mapper                       | `done`            | [PR101101][PR101101]                                                                                  |
| device            | mapping lambda expression                                    | `done`            | [D51107][D51107]                                                                                      |
| device            | clause: use_device_addr for target data                      | `done`            |                                                                                                       |
| device            | support close modifier on map clause                         | `done`            | [D55719][D55719],[D55892][D55892]                                                                     |
| device            | teams construct on the host device                           | `done`            | r371553                                                                                               |
| device            | support non-contiguous array sections for target update      | `done`            | [PR144635][PR144635]                                                                                  |
| device            | pointer attachment                                           | `partial`         | @abhinavgaba ([PR153683][PR153683], [PR210213][PR210213])                                             |
| atomic            | hints for the atomic construct                               | `done`            | [D51233][D51233]                                                                                      |
| base language     | C11 support                                                  | `done`            |                                                                                                       |
| base language     | C++11/14/17 support                                          | `done`            |                                                                                                       |
| base language     | lambda support                                               | `done`            |                                                                                                       |
| misc              | array shaping                                                | `done`            | [D74144][D74144]                                                                                      |
| misc              | library shutdown (omp_pause_resource[\_all])                 | `done`            | [D55078][D55078]                                                                                      |
| misc              | metadirectives                                               | `partial`         | [D91944][D91944], [PR128640][PR128640]                                                                |
| misc              | conditional modifier for lastprivate clause                  | `done`            |                                                                                                       |
| misc              | iterator and multidependences                                | `done`            |                                                                                                       |
| misc              | depobj directive and depobj dependency kind                  | `done`            |                                                                                                       |
| misc              | user-defined function variants                               | `done`.           | [D67294][D67294], [D64095][D64095], [D71847][D71847], [D71830][D71830], [D109635][D109635]            |
| misc              | pointer/reference to pointer based array reductions          | `done`            |                                                                                                       |
| misc              | prevent new type definitions in clauses                      | `done`            |                                                                                                       |
| memory model      | memory model update (seq_cst, acq_rel, release, acquire,...) | `done`            |                                                                                                       |

---
Source: Clang documentation by the LLVM project, https://clang.llvm.org/docs/OpenMPSupport.html. Licence: Apache-2.0 with LLVM exceptions.
