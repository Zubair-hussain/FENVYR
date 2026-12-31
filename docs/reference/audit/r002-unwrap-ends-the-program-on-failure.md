# R002: unwrap() ends the program on failure

[Documentation](../README.md) · Audit rules

unwrap() ends the program on failure.

**Severity:** low. **Weakness:** [CWE-248](../audit/cwe-248.md).

## How to fix it

Return the error with ?, or use expect with a reason.

## Code the rule reports

```
let x = f().unwrap();
```

## Code it accepts

```
let x = f()?;
```

Language: Rust.

## Run the audit

```
fenvyr sightaud path/to/your/project
```
