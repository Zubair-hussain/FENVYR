# R006: todo!() or unimplemented!() left in code

[Documentation](../README.md) · Audit rules

todo!() or unimplemented!() left in code.

**Severity:** low. **Weakness:** [CWE-400](../audit/cwe-400.md).

## How to fix it

Finish it, or return an error.

## Code the rule reports

```
todo!()
```

## Code it accepts

```
let todo = 1;
```

Language: Rust.

## Run the audit

```
fenvyr sightaud path/to/your/project
```
