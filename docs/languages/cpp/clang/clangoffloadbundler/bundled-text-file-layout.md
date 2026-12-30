# Clang Offload Bundler: Bundled Text File Layout

The text file formats are concatenated with comments that have a magic string
and bundle entry ID in between. The BNF syntax to represent a code object
bundle file is:

```
<file>    ::== <bundle> | <bundle> <file>
<bundle>  ::== <comment> <start> <bundle_id> <eol> <bundle> <eol>
               <comment> end <bundle_id> <eol>
<start>   ::== OFFLOAD_BUNDLER_MAGIC_STR__START__
<end>     ::== OFFLOAD_BUNDLER_MAGIC_STR__END__
```

**comment**

: The symbol used for starting a single-line comment in the file type of
  constituting bundles. E.g. it is ";" for ll `File Type` and "#" for "s"
  `File Type`.

**bundle_id**

: The `clang-bundle-entry-id` for the enclosing bundle.

**eol**

: The end-of-line character.

**bundle**

: The code object stored in one of the supported text file formats.

**OFFLOAD_BUNDLER_MAGIC_STR\_\_**

: The magic string that marks the existence of offloading data i.e.
  "\_\_CLANG_OFFLOAD_BUNDLE\_\_".

---
Source: Clang documentation by the LLVM project, https://clang.llvm.org/docs/ClangOffloadBundler.html. Licence: Apache-2.0 with LLVM exceptions.
