# V003: Empty catch hides the error

[Documentation](../README.md) · Audit rules

Empty catch hides the error.

**Severity:** low. **Weakness:** [CWE-396](../audit/cwe-396.md).

## How to fix it

Log it or rethrow it.

## Code the rule reports

```
catch (Exception e) {}
```

## Code it accepts

```
catch (Exception e) { log(e); }
```

Language: Java.

## Run the audit

```
fenvyr sightaud path/to/your/project
```
