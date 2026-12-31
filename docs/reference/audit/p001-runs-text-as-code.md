# P001: Runs text as code

[Documentation](../README.md) · Audit rules

Runs text as code.

**Severity:** high. **Weakness:** [CWE-95](../audit/cwe-95.md).

## How to fix it

Use ast.literal_eval or a lookup table.

## Code the rule reports

```
eval(x)
```

## Code it accepts

```
model.eval()
```

Language: Python.

## Run the audit

```
fenvyr sightaud path/to/your/project
```
