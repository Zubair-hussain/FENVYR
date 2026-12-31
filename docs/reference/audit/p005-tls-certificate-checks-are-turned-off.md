# P005: TLS certificate checks are turned off

[Documentation](../README.md) · Audit rules

TLS certificate checks are turned off.

**Severity:** high. **Weakness:** [CWE-295](../audit/cwe-295.md).

## How to fix it

Remove verify=False.

## Code the rule reports

```
requests.get(u, verify=False)
```

## Code it accepts

```
requests.get(u)
```

Language: Python.

## Run the audit

```
fenvyr sightaud path/to/your/project
```
