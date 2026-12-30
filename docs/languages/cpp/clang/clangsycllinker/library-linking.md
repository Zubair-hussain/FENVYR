# Clang SYCL Linker: Library Linking

Device bitcode libraries can be packaged into archive libraries (`.a` files)
using `llvm-ar` and linked using the `-l` option:

```console
llvm-ar rc libdevice.a func1.bc func2.bc func3.bc
clang-sycl-linker input.bc -l device -L /path/to/libs -o output.bin
```

The linker supports standard archive library search semantics:

- `-l <name>` searches for `lib<name>.a` in the directories specified by `-L`
- `-l :<exact-name>` searches for the exact filename in the `-L` paths
- Absolute paths can be passed as positional arguments: `clang-sycl-linker input.bc /path/to/libdevice.a -o output.bin`

By default, archive linking is **lazy** - only archive members (individual `.bc` files)
that resolve undefined symbols are extracted and linked. This happens at file
granularity: if any symbol in a `.bc` file is needed, all symbols in that file
are included. The linker uses a symbol-driven fixed-point algorithm: it
repeatedly scans archives to extract members that resolve currently undefined
symbols until no more extractions occur.

To force extraction of all archive members regardless of symbol resolution, use
`--whole-archive`:

```console
clang-sycl-linker input.bc --whole-archive -l device --no-whole-archive -l other -o output.bin
```

The `-u <symbol>` option can be used to force a symbol to be undefined, which
can trigger extraction of archive members that define that symbol:

```console
clang-sycl-linker input.bc -u my_init_function -l device -o output.bin
```

---
Source: Clang documentation by the LLVM project, https://clang.llvm.org/docs/ClangSYCLLinker.html. Licence: Apache-2.0 with LLVM exceptions.
