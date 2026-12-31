# X001: SQL built by joining text

[Documentation](../README.md) · Audit rules

SQL built by joining text.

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

## By language

- [Go](../audit/x001-in-go-go.md)
- [JavaScript](../audit/x001-in-javascript-javascript.md)
- [JSX](../audit/x001-in-jsx-jsx.md)
- [TypeScript](../audit/x001-in-typescript-typescript.md)
- [TSX](../audit/x001-in-tsx-tsx.md)
- [Python](../audit/x001-in-python-python.md)
- [Java](../audit/x001-in-java-java.md)
- [C#](../audit/x001-in-c-csharp.md)
- [Kotlin](../audit/x001-in-kotlin-kotlin.md)
- [PHP](../audit/x001-in-php-php.md)
- [Ruby](../audit/x001-in-ruby-ruby.md)

## Run the audit

```
fenvyr sightaud path/to/your/project
```
