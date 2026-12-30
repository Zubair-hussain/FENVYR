# Profile-guided Optimization: Further Reading

`rustc`'s PGO support relies entirely on LLVM's implementation of the feature
and is equivalent to what Clang offers via the `-fprofile-generate` /
`-fprofile-use` and `-fprofile-sample-use` flags. The [Profile Guided
Optimization][clang-pgo] section in Clang's documentation is therefore an
interesting read for anyone who wants to use PGO with Rust.

[clang-pgo]:
https://clang.llvm.org/docs/UsersManual.html#profile-guided-optimization

---
Source: The rustc book, https://doc.rust-lang.org/rustc/profile-guided-optimization.html. Licence: MIT or Apache-2.0.
