# S003: Everyone can change these files

[Documentation](../README.md) · Audit rules

Everyone can change these files.

**Severity:** medium. **Weakness:** [CWE-732](../audit/cwe-732.md).

## How to fix it

Give the narrowest permission that works, such as 755 or 640.

## Code the rule reports

```
chmod 777 a
```

## Code it accepts

```
chmod 755 a
```

Language: Shell.

## Run the audit

```
fenvyr sightaud path/to/your/project
```
