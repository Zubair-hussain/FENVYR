# engine/src/proc.rs: source of Fenvyr

[Documentation](../README.md) · Source files

Running external tools with a time limit, and finding where they live.

## Functions

- [`which`](../source/engine-proc-which.md) Looks on PATH, then in the default install folders of the Rust and Go toolchains, which are often installed without…
- [`home`](../source/engine-proc-home.md) 
- [`app_dir`](../source/engine-proc-app-dir.md) Settings and models. FENVYR_HOME overrides the default ~/.fenvyr.
- [`run`](../source/engine-proc-run.md) 
- [`run_with_secrets`](../source/engine-proc-run-with-secrets.md) For a command the user typed: their tests may need the keys in their environment.
- [`no_window`](../source/engine-proc-no-window.md) For heavy work. Your other programs get the processor first.
- [`no_window`](../source/engine-proc-no-window-2.md) 
- [`helper`](../source/engine-proc-helper.md) For a small program that mostly waits, such as curl. At the low priority of heavy work it got no turn for half a…
- [`helper`](../source/engine-proc-helper-2.md) 
- [`own_group`](../source/engine-proc-own-group.md) Outside Windows a program and all it starts share a group that can be ended at once.
- [`end_group`](../source/engine-proc-end-group.md) 
- [`own_group`](../source/engine-proc-own-group-2.md) 
- [`end_group`](../source/engine-proc-end-group-2.md) 
- [`tie_to_us`](../source/engine-proc-tie-to-us.md) 
- [`tie_to_us`](../source/engine-proc-tie-to-us-2.md) 

[engine/src/proc.rs on GitHub](https://github.com/Zubair-hussain/FENVYR/blob/main/engine/src/proc.rs)
