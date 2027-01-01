# P007: Bare except hides every error

[Documentation](../README.md) · Audit rules

Bare except hides every error.

**Severity:** low. **Weakness:** [CWE-396](../audit/cwe-396.md).

## How to fix it

Catch the exception you expect.

## Code the rule reports

```
except:
```

## Code it accepts

```
except ValueError:
```

Language: Python.

## Run the audit

```
fenvyr sightaud path/to/your/project
```
