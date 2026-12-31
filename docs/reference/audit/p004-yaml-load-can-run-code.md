# P004: yaml.load can run code

[Documentation](../README.md) · Audit rules

yaml.load can run code.

**Severity:** high. **Weakness:** [CWE-502](../audit/cwe-502.md).

## How to fix it

Use yaml.safe_load.

## Code the rule reports

```
yaml.load(f)
```

## Code it accepts

```
yaml.safe_load(f)
```

Language: Python.

## Run the audit

```
fenvyr sightaud path/to/your/project
```
