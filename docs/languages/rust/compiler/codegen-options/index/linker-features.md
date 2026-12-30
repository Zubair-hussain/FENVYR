# Codegen Options: linker-features

The `-Clinker-features` flag allows enabling or disabling specific features used during linking.

These feature flags are a flexible extension mechanism that is complementary to linker flavors,
designed to avoid the combinatorial explosion of having to create a new set of flavors for each
linker feature we'd want to use.

The flag accepts a comma-separated list of features, individually enabled (`+feature`) or disabled
(`-feature`).

Currently only one is stable, and only on the `x86_64-unknown-linux-gnu` and `loongarch64-unknown-linux-gnu` targets:
- `lld`: to toggle trying to use the lld linker, either the system-installed binary, or the self-contained
  `rust-lld` linker (via the [`-Clink-self-contained=+linker`](#link-self-contained) flag).

For example, use:
- `-Clinker-features=+lld` to opt into using the `lld` linker, when possible (see the Implementation notes below)
- `-Clinker-features=-lld` to opt out instead, for targets where it is configured as the default linker

Note that only the `-lld` opt-out is stable on the `x86_64-unknown-linux-gnu` and `loongarch64-unknown-linux-gnu` targets: `+lld` is
already the default on these targets.

#### Implementation notes

On the `x86_64-unknown-linux-gnu` and `loongarch64-unknown-linux-gnu` targets, when using the default
linker flavor (using `cc` as the linker driver), `rustc` will try to use lld by passing a `-fuse-ld=lld`
link argument to the driver. `rustc` will also try to detect if that _causes_ an error during linking
(for example, if GCC is too old to understand the flag, and returns an error) and will then retry linking
without this argument, as a fallback.

If the user _also_ passes a `-Clink-arg=-fuse-ld=$value`, both will be given to the linker
driver but the user's will be passed last, and would generally have priority over `rustc`'s.

---
Source: The rustc book, https://doc.rust-lang.org/rustc/codegen-options/index.html. Licence: MIT or Apache-2.0.
