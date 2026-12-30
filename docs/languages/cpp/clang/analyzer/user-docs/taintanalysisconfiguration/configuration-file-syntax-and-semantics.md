# Taint Analysis Configuration: Configuration file syntax and semantics

The configuration file should have valid [YAML](http://llvm.org/docs/YamlIO.html#introduction-to-yaml) syntax.

The configuration file can have the following top-level keys:
: - Filters
  - Propagations
  - Sinks

Under the `Filters` key, the user can specify a list of operations that remove taint (see `clangsa-taint-filter-details` for details).

Under the `Propagations` key, the user can specify a list of operations that introduce and propagate taint (see `clangsa-taint-propagation-details` for details).
The user can mark taint sources with a `SrcArgs` key in the `Propagation` key, while propagations have none.
The lack of the `SrcArgs` key means unconditional propagation, which is how sources are modeled.
The semantics of propagations are such, that if any of the source arguments are tainted (specified by indexes in `SrcArgs`) then all of the destination arguments (specified by indexes in `DstArgs`) also become tainted.

Under the `Sinks` key, the user can specify a list of operations where the checker should emit a bug report if tainted data reaches it (see `clangsa-taint-sink-details` for details).

### Filter syntax and semantics

An entry under `Filters` is a [YAML](http://llvm.org/docs/YamlIO.html#introduction-to-yaml) object with the following mandatory keys:
: - `Name` is a string that specifies the name of a function.
    Encountering this function during symbolic execution the checker will sanitize taint from the memory region referred to by the given arguments or return a sanitized value.
  - `Args` is a list of numbers in the range of `[-1..int_max]`.
    It indicates the indexes of arguments in the function call.
    The number `-1` signifies the return value; other numbers identify call arguments.
    The values of these arguments are considered clean after the function call.

The following keys are optional:
: - `Scope` is a string that specifies the prefix of the function's name in its fully qualified name. This option restricts the set of matching function calls. It can encode not only namespaces but struct/class names as well to match member functions.

### Propagation syntax and semantics

An entry under `Propagation` is a [YAML](http://llvm.org/docs/YamlIO.html#introduction-to-yaml) object with the following mandatory keys:
: - `Name` is a string that specifies the name of a function.
    Encountering this function during symbolic execution propagate taint from one or more arguments to other arguments and possibly the return value.
    It helps model the taint-related behavior of functions that are not analyzable otherwise.

The following keys are optional:
: - `Scope` is a string that specifies the prefix of the function's name in its fully qualified name. This option restricts the set of matching function calls.
  - `SrcArgs` is a list of numbers in the range of `[0..int_max]` that indicates the indexes of arguments in the function call.
    Taint-propagation considers the values of these arguments during the evaluation of the function call.
    If any `SrcArgs` arguments are tainted, the checker will consider all `DstArgs` arguments tainted after the call.
  - `DstArgs` is a list of numbers in the range of `[-1..int_max]` that indicates the indexes of arguments in the function call.
    The number `-1` specifies the return value of the function.
    If any `SrcArgs` arguments are tainted, the checker will consider all `DstArgs` arguments tainted after the call.
  - `VariadicType` is a string that can be one of `None`, `Dst`, `Src`.
    It is used in conjunction with `VariadicIndex` to specify arguments inside a variadic argument.
    The value of `Src` will treat every call site argument that is part of a variadic argument list as a source concerning propagation rules (as if specified by `SrcArg`).
    The value of `Dst` will treat every call site argument that is part of a variadic argument list a destination concerning propagation rules.
    The value of `None` will not consider the arguments that are part of a variadic argument list (this option is redundant but can be used to temporarily switch off handling of a particular variadic argument option without removing the VariadicIndex key).
  - `VariadicIndex` is a number in the range of `[0..int_max]`. It indicates the starting index of the variadic argument in the signature of the function.

### Sink syntax and semantics

An entry under `Sinks` is a [YAML](http://llvm.org/docs/YamlIO.html#introduction-to-yaml) object with the following mandatory keys:
: - `Name` is a string that specifies the name of a function.
    Encountering this function during symbolic execution will emit a taint-related diagnostic if any of the arguments specified with `Args` are tainted at the call site.
  - `Args` is a list of numbers in the range of `[0..int_max]` that indicates the indexes of arguments in the function call.
    The checker reports an error if any of the specified arguments are tainted.

The following keys are optional:
: - `Scope` is a string that specifies the prefix of the function's name in its fully qualified name. This option restricts the set of matching function calls.

---
Source: Clang documentation by the LLVM project, https://clang.llvm.org/docs/analyzer/user-docs/TaintAnalysisConfiguration.html. Licence: Apache-2.0 with LLVM exceptions.
