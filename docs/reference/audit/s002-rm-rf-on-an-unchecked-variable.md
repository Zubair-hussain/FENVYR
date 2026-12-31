# S002: rm -rf on an unchecked variable

[Documentation](../README.md) · Audit rules

rm -rf on an unchecked variable.

**Severity:** medium. **Weakness:** [CWE-78](../audit/cwe-78.md).

## How to fix it

If it is empty this deletes the wrong place. Use &quot;${DIR:?}&quot;.

## Code the rule reports

```
rm -rf $DIR/*
```

## Code it accepts

```
rm -rf "${DIR:?}"/*
```

Language: Shell.

## Run the audit

```
fenvyr sightaud path/to/your/project
```
