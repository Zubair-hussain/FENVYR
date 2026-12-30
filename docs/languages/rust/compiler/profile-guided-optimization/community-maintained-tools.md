# Profile-guided Optimization: Community Maintained Tools

As an alternative to directly using the compiler for Profile-Guided
Optimization, you may choose to go with `cargo-pgo`, which has an intuitive
command-line API and saves you the trouble of doing all the manual work. You can
read more about it in [cargo-pgo repository][cargo-pgo]. For now, `cargo-pgo`
supports only Instrumentation PGO.

[cargo-pgo]: https://github.com/Kobzol/cargo-pgo

For the sake of completeness, here are the corresponding steps using
`cargo-pgo` for Instrumentation PGO:

```bash
# Install if you haven't already
cargo install --locked cargo-pgo

cargo pgo build
cargo pgo optimize
```

These steps will do the following just as before:

1. Build an instrumented binary from the source code.
2. Run the instrumented binary to gather PGO profiles.
3. Use the gathered PGO profiles from the last step
   to build an optimized binary.

---
Source: The rustc book, https://doc.rust-lang.org/rustc/profile-guided-optimization.html. Licence: MIT or Apache-2.0.
