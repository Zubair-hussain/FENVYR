# X005: MD5 or SHA-1 is broken

[Documentation](../README.md) · Audit rules

MD5 or SHA-1 is broken.

**Severity:** medium. **Weakness:** [CWE-327](../audit/cwe-327.md).

## How to fix it

Use SHA-256, or argon2 for passwords.

## Code the rule reports

```
hashlib.md5(x)
```

## Code it accepts

```
hashlib.sha256(x)
```

## By language

- [Go](../audit/x005-in-go-go.md)
- [JavaScript](../audit/x005-in-javascript-javascript.md)
- [JSX](../audit/x005-in-jsx-jsx.md)
- [TypeScript](../audit/x005-in-typescript-typescript.md)
- [TSX](../audit/x005-in-tsx-tsx.md)
- [Python](../audit/x005-in-python-python.md)
- [Java](../audit/x005-in-java-java.md)
- [C#](../audit/x005-in-c-csharp.md)
- [Kotlin](../audit/x005-in-kotlin-kotlin.md)
- [PHP](../audit/x005-in-php-php.md)
- [Ruby](../audit/x005-in-ruby-ruby.md)

## Run the audit

```
fenvyr sightaud path/to/your/project
```
