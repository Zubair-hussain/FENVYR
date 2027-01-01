# R004: Uninitialised or zeroed memory

[Documentation](../README.md) · Audit rules

Uninitialised or zeroed memory.

**Severity:** medium. **Weakness:** [CWE-665](../audit/cwe-665.md).

## How to fix it

Use MaybeUninit and initialise every field.

## Code the rule reports

```
std::mem::uninitialized()
```

## Code it accepts

```
MaybeUninit::uninit()
```

Language: Rust.

## Run the audit

```
fenvyr sightaud path/to/your/project
```
