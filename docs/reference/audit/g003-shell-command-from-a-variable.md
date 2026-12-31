# G003: Shell command from a variable

[Documentation](../README.md) · Audit rules

Shell command from a variable.

**Severity:** high. **Weakness:** [CWE-78](../audit/cwe-78.md).

## How to fix it

Run the program directly with separate arguments.

## Code the rule reports

```
exec.Command("sh", "-c", cmd)
```

## Code it accepts

```
exec.Command("ls", dir)
```

Language: Go.

## Run the audit

```
fenvyr sightaud path/to/your/project
```
