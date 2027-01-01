# P006: Web app runs in debug mode

[Documentation](../README.md) · Audit rules

Web app runs in debug mode.

**Severity:** medium. **Weakness:** [CWE-489](../audit/cwe-489.md).

## How to fix it

Debug mode lets visitors run code. Read it from a setting that is off by default.

## Code the rule reports

```
app.run(debug=True)
```

## Code it accepts

```
app.run()
```

Language: Python.

## Run the audit

```
fenvyr sightaud path/to/your/project
```
