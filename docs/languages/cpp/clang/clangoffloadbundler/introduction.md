# Clang Offload Bundler: Introduction

For heterogeneous single source programming languages, use one or more
`--offload-arch=<target-id>` Clang options to specify the target IDs of the
code to generate for the offload code regions.

The tool chain may perform multiple compilations of a translation unit to
produce separate code objects for the host and potentially multiple offloaded
devices. The `clang-offload-bundler` tool may be used as part of the tool
chain to combine these multiple code objects into a single bundled code object.

The tool chain may use a bundled code object as an intermediate step so that
each tool chain step consumes and produces a single file as in traditional
non-heterogeneous tool chains. The bundled code object contains the code objects
for the host and all the offload devices.

A bundled code object may also be used to bundle just the offloaded code
objects, and embedded as data into the host code object. The host compilation
includes an `init` function that will use the runtime corresponding to the
offload kind (see `clang-offload-kind-table`) to load the offload code
objects appropriate for the devices present when the host program is executed.

`clang-offload-bundler` is located in
`clang/tools/clang-offload-bundler`.

```console
$ clang-offload-bundler -help
OVERVIEW: A tool to bundle several input files of the specified type <type>
referring to the same source file but different targets into a single
one. The resulting file can also be unbundled into different files by
this tool if -unbundle is provided.

USAGE: clang-offload-bundler [options]

OPTIONS:
  -###                   Print any external commands that are to be executed instead of actually executing them - for testing purposes.
  -allow-missing-bundles Create empty files if bundles are missing when unbundling.
  -bundle-align=<uint>   Alignment of bundle for binary files
  -check-input-archive   Check if input heterogeneous archive is valid in terms of TargetID rules.
  -compression-level=<n> Specify the compression level (integer)
  -compress              Compress output file when bundling.
  -help                  Display available options
  -hip-openmp-compatible Treat hip and hipv4 offload kinds as compatible with openmp kind, and vice versa.
  -inputs=<string>       [<input file>,...] (deprecated)
  -input=<string>        Input file. Can be specified multiple times for multiple input files.
  -list                  List bundle IDs in the bundled file.
  -mllvm=<arg>           Additional arguments to forward to LLVM's option processing
  -outputs=<string>      [<output file>,...] (deprecated)
  -output=<string>       Output file. Can be specified multiple times for multiple output files.
  -targets=<string>      [<offload kind>-<target triple>,...]
  -type=<string>         Type of the files to be bundled/unbundled.
                         Current supported types are:
                           i    - cpp-output
                           ii   - c++-cpp-output
                           cui  - cuda-cpp-output
                           hipi - hip-cpp-output
                           d    - dependency
                           ll   - llvm
                           bc   - llvm-bc
                           s    - assembler
                           o    - object
                           a    - archive of objects
                           gch  - precompiled-header
                           ast  - clang AST file
  -unbundle              Unbundle bundled file into several output files.
  -verbose               Print debug information.
  -version               Display the version of this program
```

---
Source: Clang documentation by the LLVM project, https://clang.llvm.org/docs/ClangOffloadBundler.html. Licence: Apache-2.0 with LLVM exceptions.
