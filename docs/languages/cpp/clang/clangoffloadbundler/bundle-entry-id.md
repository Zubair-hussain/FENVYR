# Clang Offload Bundler: Bundle Entry ID

Each entry in a bundled code object (see `clang-bundled-code-object-layout-text`
and `clang-bundled-code-object-layout`) has a bundle entry ID that indicates
the kind of the entry's code object and the runtime that manages it.

Bundle entry ID syntax is defined by the following BNF syntax:

```
<bundle-entry-id> ::== <offload-kind> "-" <target-triple> [ "-" <target-id> ]
```

Where:

**offload-kind**

: The runtime responsible for managing the bundled entry code object. See
  `clang-offload-kind-table`.

Note: The distinction between the `hip` and `hipv4` offload kinds is historically based.
Originally, these designations might have indicated different versions of the
code object ABI. However, as the system has evolved, the ABI version is now embedded
directly within the code object itself, making these historical distinctions irrelevant
during the unbundling process. Consequently, `hip` and `hipv4` are treated as compatible
in current implementations, facilitating interchangeable handling of code objects
without differentiation based on offload kind.

**target-triple**

: The target triple of the code object. See [Target Triple](CrossCompilation.md#target-triple).

  LLVM target triples can be with or without the optional environment field:

  `<arch><sub>-<vendor>-<sys>`, or
  `<arch><sub>-<vendor>-<sys>-<env>`

  However, in order to standardize outputs for tools that consume bitcode bundles
  and to parse a target ID containing dashes, the bundler only accepts target
  triples in the 4-field format:

  `<arch><sub>-<vendor>-<sys>-<env>`

**target-id**

: The canonical target ID of the code object. Present only if the target
  supports a target ID. See `clang-target-id`.

### Bundled Code Object Composition

- Each entry of a bundled code object must have a different bundle entry ID.
- There can be multiple entries for the same processor provided they differ
  in target feature settings.
- If there is an entry with a target feature specified as *Any*, then all
  entries must specify that target feature as *Any* for the same processor.

There may be additional target-specific restrictions.

### Compatibility Rules for Bundle Entry ID

A code object, specified using its Bundle Entry ID, can be loaded and
executed on a target processor if:

- Their offload kinds are the same or compatible.
- Their target triples are compatible.
- Their Target IDs are compatible as defined in `compatibility-target-id`.

---
Source: Clang documentation by the LLVM project, https://clang.llvm.org/docs/ClangOffloadBundler.html. Licence: Apache-2.0 with LLVM exceptions.
