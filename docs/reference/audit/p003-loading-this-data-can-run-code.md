# P003: Loading this data can run code

[Documentation](../README.md) · Audit rules

Loading this data can run code.

**Severity:** high. **Weakness:** [CWE-502](../audit/cwe-502.md).

## How to fix it

Use json, or safetensors for models.

## Code the rule reports

```
pickle.load(f)
```

## Code it accepts

```
json.load(f)
```

Language: Python.

## Run the audit

```
fenvyr sightaud path/to/your/project
```
