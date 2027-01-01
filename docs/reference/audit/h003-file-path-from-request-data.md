# H003: File path from request data

[Documentation](../README.md) · Audit rules

File path from request data.

**Severity:** high. **Weakness:** [CWE-98](../audit/cwe-98.md).

## How to fix it

Pick the file from a fixed list.

## Code the rule reports

```
include $_GET['p'];
```

## Code it accepts

```
include 'a.php';
```

Language: PHP.

## Run the audit

```
fenvyr sightaud path/to/your/project
```
