# P010: Default value is shared between calls

[Documentation](../README.md) · Audit rules

Default value is shared between calls.

**Severity:** medium. **Weakness:** [CWE-665](../audit/cwe-665.md).

## How to fix it

Default to None and create the list inside.

## Code the rule reports

```
def f(a=[]):
```

## Code it accepts

```
def f(a=None):
```

Language: Python.

## Run the audit

```
fenvyr sightaud path/to/your/project
```
