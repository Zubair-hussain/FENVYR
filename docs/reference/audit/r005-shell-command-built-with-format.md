# R005: Shell command built with format!

[Documentation](../README.md) · Audit rules

Shell command built with format!.

**Severity:** high. **Weakness:** [CWE-78](../audit/cwe-78.md).

## How to fix it

Call the program directly and pass each value with .arg().

## Code the rule reports

```
Command::new("sh").arg("-c").arg(format!("ls {}", d))
```

## Code it accepts

```
Command::new("ls").arg(d)
```

Language: Rust.

## Run the audit

```
fenvyr sightaud path/to/your/project
```
