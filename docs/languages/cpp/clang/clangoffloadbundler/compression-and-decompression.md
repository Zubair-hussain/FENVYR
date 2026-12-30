# Clang Offload Bundler: Compression and Decompression

`clang-offload-bundler` provides features to compress and decompress the full
bundle, leveraging inherent redundancies within the bundle entries. Use the
`-compress` command-line option to enable this compression capability.

The compressed offload bundle begins with a header followed by the compressed binary data:

**Magic Number (4 bytes)**:

: This is a unique identifier to distinguish compressed offload bundles. The
  value is the string 'CCOB' (Compressed Clang Offload Bundle).

**Version Number (16-bit unsigned int)**:
: This denotes the version of the compressed offload bundle format. The current
  version is `3`.

**Compression Method (16-bit unsigned int)**:
: This field indicates the compression method used. The value corresponds to
  either `zlib` or `zstd`, represented as a 16-bit unsigned integer cast from
  the LLVM compression enumeration.

**Total File Size (unsigned int, 32-bit in v2, 64-bit in v3)**:
: This is the total size (in bytes) of the file, including the header.
  Available in version 2 and above.

**Uncompressed Binary Size (unsigned int, 32-bit in v2, 64-bit in v3)**:
: This is the size (in bytes) of the binary data before it was compressed.

**Hash (64-bit unsigned int)**:
: This is a 64-bit truncated MD5 hash of the uncompressed binary data. It
  serves for verification and caching purposes.

**Compressed Data**:
: The actual compressed binary data follows the header. Its size can be
  inferred from the total size of the file minus the header size.

**Note:** with older HIP runtimes that support version 2 only, set the environment
variable `COMPRESSED_BUNDLE_FORMAT_VERSION=2`.

---
Source: Clang documentation by the LLVM project, https://clang.llvm.org/docs/ClangOffloadBundler.html. Licence: Apache-2.0 with LLVM exceptions.
