# Assembling a Complete Toolchain: Tools

% FIXME: Describe DWARF-related tools

A complete compilation of C family programming languages typically
involves the following pipeline of tools, some of which are omitted
in some compilations:

- **Preprocessor**: This performs the actions of the C preprocessor:
  expanding #includes and #defines.
  The `-E` flag instructs Clang to stop after this step.
- **Parsing**: This parses and semantically analyzes the source language and
  builds a source-level intermediate representation ("AST"), producing a
  `precompiled header (PCH)`,
  preamble, or
  `precompiled module file (PCM)`,
  depending on the input.
  The `-precompile` flag instructs Clang to stop after this step. This is
  the default when the input is a header file.
- **IR generation**: This converts the source-level intermediate representation
  into an optimizer-specific intermediate representation (IR); for Clang, this
  is LLVM IR.
  The `-emit-llvm` flag instructs Clang to stop after this step. If combined
  with `-S`, Clang will produce textual LLVM IR; otherwise, it will produce
  LLVM IR bitcode.
- **Compiler backend**: This converts the intermediate representation
  into target-specific assembly code.
  The `-S` flag instructs Clang to stop after this step.
- **Assembler**: This converts target-specific assembly code into
  target-specific machine code object files.
  The `-c` flag instructs Clang to stop after this step.
- **Linker**: This combines multiple object files into a single image
  (either a shared object or an executable).

Clang provides all of these pieces other than the linker. When multiple
steps are performed by the same tool, it is common for the steps to be
fused together to avoid creating intermediate files.

When given an output of one of the above steps as an input, earlier steps
are skipped (for instance, a `.s` file input will be assembled and linked).

The Clang driver can be invoked with the `-###` flag (this argument will need
to be escaped under most shells) to see which commands it would run for the
above steps, without running them. The `-v` (verbose) flag will print the
commands in addition to running them.

### Clang frontend

The Clang frontend (`clang -cc1`) is used to compile C family languages. The
command-line interface of the frontend is considered to be an implementation
detail, intentionally has no external documentation, and is subject to change
without notice.

### Language frontends for other languages

Clang can be provided with inputs written in non-C-family languages. In such
cases, an external tool will be used to compile the input. The
currently-supported languages are:

- Ada (`-x ada`, `.ad[bs]`)
- Fortran (`-x f95`, `.f`, `.f9[05]`, `.for`, `.fpp`, case-insensitive)
- Java (`-x java`)

In each case, GCC will be invoked to compile the input.

### Assembler

Clang can either use LLVM's integrated assembler or an external system-specific
tool (for instance, the GNU Assembler on GNU OSes) to produce machine code from
assembly.
By default, Clang uses LLVM's integrated assembler on all targets where it is
supported. If you wish to use the system assembler instead, use the
`-fno-integrated-as` option.

### Linker

Clang can be configured to use one of several different linkers:

- GNU ld
- GNU gold
- LLVM's [lld](https://lld.llvm.org)
- MSVC's link.exe

Link-time optimization is natively supported by lld, and supported via
a [linker plugin](https://llvm.org/docs/GoldPlugin.html) when using gold.

The default linker varies between targets, and can be overridden via the
`-fuse-ld=<linker name>` flag.

---
Source: Clang documentation by the LLVM project, https://clang.llvm.org/docs/Toolchain.html. Licence: Apache-2.0 with LLVM exceptions.
