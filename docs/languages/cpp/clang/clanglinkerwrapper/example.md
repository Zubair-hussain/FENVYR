# Clang Linker Wrapper: Example

This tool links object files with offloading images embedded within it using the
`-fembed-offload-object` flag in Clang. Given an input file containing the
magic section we can pass it to this tool to extract the data contained at that
section and run a device linking job on it.

```console
clang-linker-wrapper --host-triple=x86_64 --linker-path=/usr/bin/ld -- <Args>
```

For an MSVC-style linker (`link.exe`, `lld-link`), pass `--linker-flavor=msvc`
so that options such as `-libpath:` are understood and options such as `-link`
and `-LTCG` are passed through unchanged, instead of being misread as `-l ink`
and `-L TCG`. The host linker arguments are parsed as GNU-style (`ld`, `ld.lld`)
by default. The Clang driver passes this option when it builds an MSVC-style
link.

```console
clang-linker-wrapper --host-triple=x86_64-pc-windows-msvc --linker-flavor=msvc \
  --linker-path=lld-link -- <Args>
```

---
Source: Clang documentation by the LLVM project, https://clang.llvm.org/docs/ClangLinkerWrapper.html. Licence: Apache-2.0 with LLVM exceptions.
