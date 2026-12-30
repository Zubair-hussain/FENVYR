# Codegen Options: link-self-contained

This flag controls whether the linker will use libraries and objects shipped with Rust instead of
those in the system.  It also controls which binary is used for the linker itself. This allows
overriding cases when detection fails or the user wants to use shipped libraries.

You can enable or disable the usage of any self-contained components using one of the following values:

* no value: rustc will use heuristic to disable self-contained mode if system has necessary tools.
* `y`, `yes`, `on`, `true`: use only libraries/objects shipped with Rust.
* `n`, `no`, `off` or `false`: rely on the user or the linker to provide non-Rust libraries/objects.

It is also possible to enable or disable specific self-contained components in a more granular way.
You can pass a comma-separated list of self-contained components, individually enabled
(`+component`) or disabled (`-component`).

Currently, only the `linker` granular option is stabilized, and only on the `x86_64-unknown-linux-gnu` and
`loongarch64-unknown-linux-gnu` targets:
- `linker`: toggle the usage of self-contained linker binaries (linker, dlltool, and their necessary libraries)

Note that only the `-linker` opt-out is stable on the `x86_64-unknown-linux-gnu` and `loongarch64-unknown-linux-gnu`
targets: `+linker` is already the default on these targets.

#### Implementation notes

On the `x86_64-unknown-linux-gnu` and `loongarch64-unknown-linux-gnu` targets, when using the default
linker flavor (using `cc` as the linker driver) and linker features (to try using `lld`), `rustc` will
try to use the self-contained linker by passing a `-B /path/to/sysroot/` link argument to the driver to
find `rust-lld` in the sysroot. For backwards-compatibility, and to limit name and `PATH` collisions,
this is done using a shim executable (the `lld-wrapper` tool) that forwards execution to the `rust-lld`
executable itself.

---
Source: The rustc book, https://doc.rust-lang.org/rustc/codegen-options/index.html. Licence: MIT or Apache-2.0.
