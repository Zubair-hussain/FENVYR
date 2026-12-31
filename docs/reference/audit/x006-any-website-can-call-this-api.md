# X006: Any website can call this API

[Documentation](../README.md) · Audit rules

Any website can call this API.

**Severity:** medium. **Weakness:** [CWE-942](../audit/cwe-942.md).

## How to fix it

List the sites that are allowed.

## Code the rule reports

```
h.set('Access-Control-Allow-Origin', '*')
```

## Code it accepts

```
h.set('Access-Control-Allow-Origin', site)
```

## By language

- [Go](../audit/x006-in-go-go.md)
- [JavaScript](../audit/x006-in-javascript-javascript.md)
- [JSX](../audit/x006-in-jsx-jsx.md)
- [TypeScript](../audit/x006-in-typescript-typescript.md)
- [TSX](../audit/x006-in-tsx-tsx.md)
- [Python](../audit/x006-in-python-python.md)
- [Java](../audit/x006-in-java-java.md)
- [C#](../audit/x006-in-c-csharp.md)
- [Kotlin](../audit/x006-in-kotlin-kotlin.md)
- [PHP](../audit/x006-in-php-php.md)
- [Ruby](../audit/x006-in-ruby-ruby.md)

## Run the audit

```
fenvyr sightaud path/to/your/project
```
