# Allocation Tokens: Token Assignment Mode

The default mode to calculate tokens is:

- `typehashpointersplit`: This mode assigns a token ID based on the hash of
  the allocated type's name, where the top half ID-space is reserved for types
  that contain pointers and the bottom half for types that do not contain
  pointers.

Other token ID assignment modes are supported, but they may be subject to
change or removal. These may (experimentally) be selected with `-Xclang
-falloc-token-mode=<mode>`:

- `typehash`: This mode assigns a token ID based on the hash of the allocated
  type's name.
- `typefunchashpointersplit`: This mode assigns a token ID based on the hash of
  the allocated type's name and the hash of the name of the function containing
  the allocation. The upper half of the token ID bits is the type name hash,
  the lower half of the token ID bits is the function name hash, and the most
  significant bit is a flag indicating whether the type contains pointers.
- `typefunchash`: Like `typefunchashpointersplit`, but without the pointer flag.
- `random`: This mode assigns a statically-determined random token ID to each
  allocation site.
- `increment`: This mode assigns a simple, incrementally increasing token ID
  to each allocation site.

The following command-line options affect generated token IDs:

- `-falloc-token-max=<N>`
  : Configures the maximum number of token IDs. By default the number of tokens
    is bounded by `SIZE_MAX`.

    - In the `typefunchashpointersplit` and `typefunchash` modes, the number of
      token IDs is `N` rounded down to a power of two. As an exception, if `N`
      is of the form `2^k-1` (e.g. the default `SIZE_MAX`), all `k` bits are
      used and token IDs are in `[0, N]`, i.e. a token ID may be equal to `N`.

---
Source: Clang documentation by the LLVM project, https://clang.llvm.org/docs/AllocToken.html. Licence: Apache-2.0 with LLVM exceptions.
