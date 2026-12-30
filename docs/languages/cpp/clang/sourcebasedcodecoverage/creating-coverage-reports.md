# Source-based Code Coverage: Creating coverage reports

Raw profiles must be **indexed** before they can be used to generate
coverage reports. This is done using the "merge" tool in `llvm-profdata`
(which can combine multiple raw profiles and index them at the same time):

```console
# Step 3(a): Index the raw profile.
% llvm-profdata merge -sparse foo.profraw -o foo.profdata
```

For an example of merging multiple profiles created by testing,
see the LLVM [coverage build script](https://github.com/llvm/llvm-zorg/blob/main/zorg/jenkins/jobs/jobs/llvm-coverage).

There are multiple different ways to render coverage reports. The simplest
option is to generate a line-oriented report:

```console
# Step 3(b): Create a line-oriented coverage report.
% llvm-cov show ./foo -instr-profile=foo.profdata
```

This report includes a summary view as well as dedicated sub-views for
templated functions and their instantiations. For our example program, we get
distinct views for `foo<int>(...)` and `foo<float>(...)`. If
`-show-line-counts-or-regions` is enabled, `llvm-cov` displays sub-line
region counts (even in macro expansions):

```none
    1|   20|#define BAR(x) ((x) || (x))
                           ^20     ^2
    2|    2|template <typename T> void foo(T x) {
    3|   22|  for (unsigned I = 0; I < 10; ++I) { BAR(I); }
                                   ^22     ^20  ^20^20
    4|    2|}
------------------
| void foo<int>(int):
|      2|    1|template <typename T> void foo(T x) {
|      3|   11|  for (unsigned I = 0; I < 10; ++I) { BAR(I); }
|                                     ^11     ^10  ^10^10
|      4|    1|}
------------------
| void foo<float>(int):
|      2|    1|template <typename T> void foo(T x) {
|      3|   11|  for (unsigned I = 0; I < 10; ++I) { BAR(I); }
|                                     ^11     ^10  ^10^10
|      4|    1|}
------------------
```

If `--show-branches=count` and `--show-expansions` are also enabled, the
sub-views will show detailed branch coverage information in addition to the
region counts:

```none
------------------
| void foo<float>(int):
|      2|    1|template <typename T> void foo(T x) {
|      3|   11|  for (unsigned I = 0; I < 10; ++I) { BAR(I); }
|                                     ^11     ^10  ^10^10
|  ------------------
|  |  |    1|     10|#define BAR(x) ((x) || (x))
|  |  |                             ^10     ^1
|  |  |  ------------------
|  |  |  |  Branch (1:17): [True: 9, False: 1]
|  |  |  |  Branch (1:24): [True: 0, False: 1]
|  |  |  ------------------
|  ------------------
|  |  Branch (3:23): [True: 10, False: 1]
|  ------------------
|      4|    1|}
------------------
```

If the application was instrumented for Modified Condition/Decision Coverage
(MC/DC) using the clang option `-fcoverage-mcdc`, an MC/DC subview can be
enabled using `--show-mcdc` that will show detailed MC/DC information for
each complex condition boolean expression containing at most six conditions.

To generate a file-level summary of coverage statistics instead of a
line-oriented report, try:

```console
# Step 3(c): Create a coverage summary.
% llvm-cov report ./foo -instr-profile=foo.profdata
Filename           Regions    Missed Regions     Cover   Functions  Missed Functions  Executed       Lines      Missed Lines     Cover     Branches    Missed Branches     Cover
--------------------------------------------------------------------------------------------------------------------------------------------------------------------------------
/tmp/foo.cc             13                 0   100.00%           3                 0   100.00%          13                 0   100.00%           12                  2    83.33%
--------------------------------------------------------------------------------------------------------------------------------------------------------------------------------
TOTAL                   13                 0   100.00%           3                 0   100.00%          13                 0   100.00%           12                  2    83.33%
```

The `llvm-cov` tool supports specifying a custom demangler, writing out
reports in a directory structure, and generating HTML reports. For the full
list of options, please refer to the [command guide](https://llvm.org/docs/CommandGuide/llvm-cov.html).

A few final notes:

- The `-sparse` flag is optional but can produce dramatically smaller
  indexed profiles. This option should not be used if the indexed profile will
  be reused for PGO.

- Raw profiles can be discarded after they are indexed. Advanced use of the
  profile runtime library allows an instrumented program to merge profiling
  information directly into an existing raw profile on disk. The details are
  out of scope.

- The `llvm-profdata` tool can be used to merge multiple raw or
  indexed profiles. To combine profiling data from multiple runs of a program,
  try e.g:

  ```console
  % llvm-profdata merge -sparse foo1.profraw foo2.profdata -o foo3.profdata
  ```

---
Source: Clang documentation by the LLVM project, https://clang.llvm.org/docs/SourceBasedCodeCoverage.html. Licence: Apache-2.0 with LLVM exceptions.
