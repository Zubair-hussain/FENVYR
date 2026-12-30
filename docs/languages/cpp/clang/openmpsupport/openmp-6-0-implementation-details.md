# OpenMP Support: OpenMP 6.0 Implementation Details

The following table provides a quick overview of various OpenMP 6.0 features
and their implementation status. Please post on the
[Discourse forums (Runtimes - OpenMP category)] for more
information or if you want to help with the
implementation.

For Fortran, see [Flang OpenMP 6.0 support](https://flang.llvm.org/docs/OpenMPSupport.html#openmp-6-0).

| Feature                                                  | Status              | Reviews                                                                                                  |
| -------------------------------------------------------- | ------------------- | -------------------------------------------------------------------------------------------------------- |
| free-agent threads                                       | `unclaimed`   |                                                                                                          |
| threadset clause                                         | `partial`     | Parse/Sema/Codegen: [PR135807][PR135807]                                                                 |
| Recording of task graphs                                 | `in progress` | Clang directive parsing/sema, no code generation yet: [PR194050][PR194050]                               |
| Parallel inductions                                      | `unclaimed`   |                                                                                                          |
| init_complete for scan directive                         | `unclaimed`   |                                                                                                          |
| loop interchange transformation                          | `done`        | Clang (interchange): [PR93022][PR93022] Clang (permutation): [PR92030][PR92030]                          |
| loop reverse transformation                              | `done`        | [PR92916][PR92916]                                                                                       |
| loop stripe transformation                               | `done`        | [PR119891][PR119891]                                                                                     |
| loop index set splitting transformation                  | `done`        | C/C++: @loopacino                                                                                        |
| counts clause on loop split                              | `done`        | C/C++: @loopacino                                                                                        |
| loop transformation apply clause                         | `unclaimed`   |                                                                                                          |
| loop fuse transformation                                 | `done`        | Clang: [PR139293][PR139293] Flang/MLIR: [PR161213][PR161213] [PR168898][PR168898]                        |
| task_iteration                                           | `unclaimed`   |                                                                                                          |
| memscope clause for atomic and flush                     | `partial`     | Clang only                                                                                               |
| transparent clause (hull tasks)                          | `partial`     | Clang parsing/sema [PR174646][PR174646]                                                                  |
| rule-based compound directives                           | `in progress` | kparzysz                                                                                                 |
| C23, C++23                                               | `unclaimed`   |                                                                                                          |
| decl attribute for declarative directives                | `unclaimed`   |                                                                                                          |
| C attribute syntax                                       | `unclaimed`   |                                                                                                          |
| Optional argument for all clauses                        | `partial`     | Parse/Sema (nowait): [PR159628][PR159628], (nogroup): [PR252456][PR252456]                               |
| Function references for locator list items               | `unclaimed`   |                                                                                                          |
| All clauses accept directive name modifier               | `unclaimed`   |                                                                                                          |
| Extensions to depobj construct                           | `unclaimed`   |                                                                                                          |
| Extensions to atomic construct                           | `unclaimed`   |                                                                                                          |
| Private reductions                                       | `partial`     | Parse/Sema: [PR129938][PR129938] Codegen: [PR134709][PR134709]                                           |
| Self maps                                                | `partial`     | parsing/sema done: [PR129888][PR129888]                                                                  |
| Release map type for declare mapper                      | `unclaimed`   |                                                                                                          |
| Extensions to interop construct                          | `unclaimed`   |                                                                                                          |
| no_openmp_constructs                                     | `done`        | [PR125933][PR125933]                                                                                     |
| safe_sync and progress with identifier and API           | `unclaimed`   |                                                                                                          |
| OpenMP directives in concurrent loop regions             | `done`        | [PR125621][PR125621]                                                                                     |
| atomics constructs on concurrent loop regions            | `done`        | [PR125621][PR125621]                                                                                     |
| device_type clause for target construct                  | `unclaimed`   |                                                                                                          |
| nowait for ancestor target directives                    | `unclaimed`   |                                                                                                          |
| New API for devices' num_teams/thread_limit              | `unclaimed`   |                                                                                                          |
| Host and device environment variables                    | `in progress` | @amitamd7                                                                                                |
| num_threads ICV and clause accepts list                  | `unclaimed`   |                                                                                                          |
| Numeric names for environment variables                  | `unclaimed`   |                                                                                                          |
| Increment between places for OMP_PLACES                  | `unclaimed`   |                                                                                                          |
| OMP_AVAILABLE_DEVICES envirable                          | `unclaimed`   | (should wait for "Traits for default device envirable" being done)                                       |
| Traits for default device envirable                      | `in progress` | ro-i                                                                                                     |
| Optionally omit array length expression                  | `done`        | (Parse) [PR148048][PR148048], (Sema) [PR152786][PR152786]                                                |
| Canonical loop sequences                                 | `in progress` | Clang: [PR139293][PR139293]                                                                              |
| default clause at target construct                       | `done`        | [PR162910][PR162910]                                                                                     |
| ref count update use_device_{ptr, addr}                  | `unclaimed`   |                                                                                                          |
| Clarifications to implicit reductions                    | `unclaimed`   |                                                                                                          |
| ref modifier for map clauses                             | `in progress` |                                                                                                          |
| map-type modifiers in arbitrary position                 | `done`        | [PR90499][PR90499]                                                                                       |
| Lift nesting restriction on concurrent loop              | `done`        | [PR125621][PR125621]                                                                                     |
| priority clause for target constructs                    | `unclaimed`   |                                                                                                          |
| changes to target_data construct                         | `unclaimed`   |                                                                                                          |
| Non-const do_not_sync for nowait/nogroup                 | `unclaimed`   |                                                                                                          |
| need_device_addr modifier for adjust_args clause         | `partial`     | Parsing/Sema: [PR143442][PR143442] [PR149586][PR149586]                                                  |
| Prescriptive num_threads                                 | `done`        | [PR160659][PR160659] [PR146403][PR146403] [PR146404][PR146404] [PR146405][PR146405]                      |
| Message and severity clauses                             | `done`        | [PR146093][PR146093]                                                                                     |
| Local clause on declare target                           | `done`        | clang Parse/Sema: [PR186281][PR186281] clang Codegen: [PR196431][PR196431]                               |
| groupprivate directive                                   | `in progress` | Clang parse/sema: [PR158134][PR158134]                                                                   |
| variable-category on default clause                      | `done`        |                                                                                                          |
| Changes to omp_target_is_accessible                      | `in progress` |                                                                                                          |
| defaultmap implicit-behavior 'storage'                   | `done`        | [PR158336][PR158336]                                                                                     |
| defaultmap implicit-behavior 'private'                   | `done`        | [PR158712][PR158712]                                                                                     |
| OMPT: ompt_get_buffer_limits entry point                 | `partial`     | Definition: [PR195829][PR195829]                                                                         |
| OMPT: ompt_any_record_ompt_t for device tracing          | `done`        | [PR195829][PR195829]                                                                                     |
| OMPT: ompt_target_data_transfer_rect(_async) & subvolume | `partial`     | Enum: [PR195829][PR195829]                                                                               |
| OMPT: ompt_target_data_transfer(_async)                  | `partial`     | Enum: [PR195829][PR195829]                                                                               |
| OMPT: ompt_target_data_memset(_async)                    | `partial`     | Enum: [PR195829][PR195829] Callbacks: [PR194168][PR194168]                                               |
| OMPT: workdistribute work callback enum                  | `partial`     | Enum: [PR195829][PR195829]                                                                               |
| OMPT: transparent task flag enum (importing/exporting)   | `partial`     | Enum: [PR195829][PR195829]                                                                               |
| OMPT: dependence type {out, inout}_all_memory            | `partial`     | Enum: [PR195829][PR195829]                                                                               |
| OMPT: removed master callback                            | `unclaimed`   |                                                                                                          |
| OMPT: removed sync_region_barrier(_implicit) enum value  | `unclaimed`   |                                                                                                          |

---
Source: Clang documentation by the LLVM project, https://clang.llvm.org/docs/OpenMPSupport.html. Licence: Apache-2.0 with LLVM exceptions.
