# R003: transmute reinterprets memory

[Documentation](../README.md) · Audit rules

transmute reinterprets memory.

**Severity:** high. **Weakness:** [CWE-843](../audit/cwe-843.md).

## How to fix it

Use from_ne_bytes, a cast, or bytemuck.

## Code the rule reports

```
std::mem::transmute(x)
```

## Code it accepts

```
u32::from_ne_bytes(x)
```

Language: Rust.

## Run the audit

```
fenvyr sightaud path/to/your/project
```
