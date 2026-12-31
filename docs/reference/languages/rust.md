# Rust support in Fenvyr

[Documentation](../README.md) · Languages

Files: `.rs`

## Finding errors

With cargo, Fenvyr runs the real checker. Without it, only built-in checks run, and Fenvyr says so.

## Audit rules

- [R001: unsafe block](../audit/r001-unsafe-block.md) (medium)
- [R002: unwrap() ends the program on failure](../audit/r002-unwrap-ends-the-program-on-failure.md) (low)
- [R003: transmute reinterprets memory](../audit/r003-transmute-reinterprets-memory.md) (high)
- [R004: Uninitialised or zeroed memory](../audit/r004-uninitialised-or-zeroed-memory.md) (medium)
- [R005: Shell command built with format!](../audit/r005-shell-command-built-with-format.md) (high)
- [R006: todo!() or unimplemented!() left in code](../audit/r006-todo-or-unimplemented-left-in-code.md) (low)
- [X002: Private key in the project](../audit/x002-private-key-in-the-project.md) (critical)
- [X003: Service key in the project](../audit/x003-service-key-in-the-project.md) (critical)
- [X004: Password written in the code](../audit/x004-password-written-in-the-code.md) (high)
