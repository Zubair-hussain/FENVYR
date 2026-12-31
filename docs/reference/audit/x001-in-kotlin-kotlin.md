# SQL built by joining text in Kotlin

[Documentation](../README.md) · Audit rules for Kotlin

Rule X001 reads Kotlin files (.kt, .kts).

**Severity:** high. **Weakness:** [CWE-89](../audit/cwe-89.md).

## How to fix it

Use placeholders and pass the values separately.

## Code the rule reports

```
db.query("SELECT * FROM users WHERE id=" + id)
```

## Code it accepts

```
db.query("SELECT * FROM users WHERE id=?", id)
```

## Check your project

```
fenvyr sightaud path/to/your/project --fail-on high
```

## See also

- [Rule X001](../audit/x001-sql-built-by-joining-text.md)
