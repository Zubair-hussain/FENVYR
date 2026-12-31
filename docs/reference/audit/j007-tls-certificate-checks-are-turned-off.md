# J007: TLS certificate checks are turned off

[Documentation](../README.md) · Audit rules

TLS certificate checks are turned off.

**Severity:** high. **Weakness:** [CWE-295](../audit/cwe-295.md).

## How to fix it

Remove it, and add your own CA if you need one.

## Code the rule reports

```
{ rejectUnauthorized: false }
```

## Code it accepts

```
{ rejectUnauthorized: true }
```

## By language

- [JavaScript](../audit/j007-in-javascript-javascript.md)
- [JSX](../audit/j007-in-jsx-jsx.md)
- [TypeScript](../audit/j007-in-typescript-typescript.md)
- [TSX](../audit/j007-in-tsx-tsx.md)

## Run the audit

```
fenvyr sightaud path/to/your/project
```
