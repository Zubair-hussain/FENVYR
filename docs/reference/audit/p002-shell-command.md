# P002: Shell command

[Documentation](../README.md) · Audit rules

Shell command.

**Severity:** high. **Weakness:** [CWE-78](../audit/cwe-78.md).

## How to fix it

Pass a list of arguments and leave shell=True out.

## Code the rule reports

```
subprocess.run(c, shell=True)
```

## Code it accepts

```
subprocess.run([c])
```

Language: Python.

## Run the audit

```
fenvyr sightaud path/to/your/project
```
