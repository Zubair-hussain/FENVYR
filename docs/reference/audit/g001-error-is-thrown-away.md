# G001: Error is thrown away

[Documentation](../README.md) · Audit rules

Error is thrown away.

**Severity:** medium. **Weakness:** [CWE-391](../audit/cwe-391.md).

## How to fix it

Check err, or explain in a comment why it cannot matter.

## Code the rule reports

```
v, _ := strconv.Atoi(s)
```

## Code it accepts

```
v, err := strconv.Atoi(s)
```

Language: Go.

## Run the audit

```
fenvyr sightaud path/to/your/project
```
