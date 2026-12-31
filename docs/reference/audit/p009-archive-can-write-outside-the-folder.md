# P009: Archive can write outside the folder

[Documentation](../README.md) · Audit rules

Archive can write outside the folder.

**Severity:** medium. **Weakness:** [CWE-22](../audit/cwe-22.md).

## How to fix it

Pass filter=&#x27;data&#x27; to extractall.

## Code the rule reports

```
t.extractall(p)
```

## Code it accepts

```
t.extractall(p, filter='data')
```

Language: Python.

## Run the audit

```
fenvyr sightaud path/to/your/project
```
