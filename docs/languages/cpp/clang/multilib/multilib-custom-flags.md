# Multilib: Multilib custom flags

### Introduction

The multilib mechanism supports library variants that correspond to target,
code generation or language command-line flags. Examples include `--target`,
`-mcpu`, `-mfpu`, `-mbranch-protection`, `-fno-rtti`. However, some library
variants are particular to features that do not correspond to any command-line
option. Multithreading and semihosting, for instance, have no associated
compiler option.

In order to support the selection of variants for which no compiler option
exists, the multilib specification includes the concept of *custom flags*.
These flags have no impact on code generation and are only used in the multilib
processing.

Multilib custom flags follow this format in the driver invocation:

```
-fmultilib-flag=<value>
```

They are fed into the multilib system alongside the remaining flags.

### Custom flag declarations

Custom flags can be declared in the YAML file under the *Flags* section.

```yaml
Flags:
- Name: multithreaded
  Values:
  - Name: no-multithreaded
    MacroDefines: [__SINGLE_THREAD__]
  - Name: multithreaded
  Default: no-multithreaded
```

- Name: the name to categorize a flag.
- Values: a list of flag Values (defined below).
- Default: it specifies the name of the value this flag should take if not
  specified in the command-line invocation. It must be one value from the Values
  field.

Each flag *Value* is defined as:

- Name: name of the value. This is the string to be used in
  `-fmultilib-flag=<string>`.
- MacroDefines: a list of strings to be used as macro definitions. Each string
  is fed into the driver as `-D<string>`.

The namespace of flag values is common across all flags. This means that flag
value names must be unique.

### Usage of custom flags in the *Variants* specifications

Library variants should list their requirement on one or more custom flags like
they do for any other flag. Each requirement must be listed as
`-fmultilib-flag=<value>`.

A variant that does not specify a requirement on one particular flag can be
matched against any value of that flag.

---
Source: Clang documentation by the LLVM project, https://clang.llvm.org/docs/Multilib.html. Licence: Apache-2.0 with LLVM exceptions.
