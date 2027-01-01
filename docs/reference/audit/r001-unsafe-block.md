# R001: unsafe block

[Documentation](../README.md) · Audit rules

unsafe block.

**Severity:** medium. **Weakness:** [CWE-119](../audit/cwe-119.md).

## How to fix it

Keep it small and write a SAFETY comment that says why it is sound.

## Code the rule reports

```
unsafe { *p }
```

## Code it accepts

```
let unsafe_count = 1;
```

Language: Rust.

## Run the audit

```
fenvyr sightaud path/to/your/project
```
