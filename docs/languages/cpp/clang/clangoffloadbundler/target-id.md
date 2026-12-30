# Clang Offload Bundler: Target ID

A target ID is used to indicate the processor and optionally its configuration,
expressed by a set of target features, that affect ISA generation. It is target
specific if a target ID is supported, or if the target triple alone is
sufficient to specify the ISA generation.

It is used with the `-mcpu=<target-id>` and `--offload-arch=<target-id>`
Clang compilation options to specify the kind of code to generate.

It is also used as part of the bundle entry ID to identify the code object. See
`clang-bundle-entry-id`.

Target ID syntax is defined by the following BNF syntax:

```
<target-id> ::== <processor> ( ":" <target-feature> ( "+" | "-" ) )*
```

Where:

**processor**

: Is the target-specific processor or any alternative processor name.

**target-feature**

: Is a target feature name that is supported by the processor. Each target
  feature must appear at most once in a target ID and can have one of three
  values:

  *Any*

  : Specified by omitting the target feature from the target ID.
    A code object compiled with a target ID specifying the default
    value of a target feature can be loaded and executed on a processor
    configured with the target feature on or off.

  *On*

  : Specified by `+`, indicating the target feature is enabled. A code
    object compiled with a target ID specifying a target feature on
    can only be loaded on a processor configured with the target feature on.

  *Off*

  : Specified by `-`, indicating the target feature is disabled. A code
    object compiled with a target ID specifying a target feature off
    can only be loaded on a processor configured with the target feature off.

### Compatibility Rules for Target ID

A code object compiled for a Target ID is considered compatible for a
target if:

- Their processor is the same.
- Their feature set is compatible as defined above.

There are two forms of target ID:

*Non-Canonical Form*

: The non-canonical form is used as the input to user commands to allow the user
  greater convenience. It allows both the primary and alternative processor name
  to be used and the target features may be specified in any order.

*Canonical Form*

: The canonical form is used for all generated output to allow greater
  convenience for tools that consume the information. It is also used for
  internal passing of information between tools. Only the primary and not
  alternative processor name is used and the target features are specified in
  alphabetic order. Command line tools convert non-canonical form to canonical
  form.

---
Source: Clang documentation by the LLVM project, https://clang.llvm.org/docs/ClangOffloadBundler.html. Licence: Apache-2.0 with LLVM exceptions.
