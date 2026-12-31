# J001: Runs text as code

[Documentation](../README.md) · Audit rules

Runs text as code.

**Severity:** high. **Weakness:** [CWE-95](../audit/cwe-95.md).

## How to fix it

Use JSON.parse or a lookup table.

## Code the rule reports

```
eval(input)
```

## Code it accepts

```
model.eval(input)
```

## By language

- [JavaScript](../audit/j001-in-javascript-javascript.md)
- [JSX](../audit/j001-in-jsx-jsx.md)
- [TypeScript](../audit/j001-in-typescript-typescript.md)
- [TSX](../audit/j001-in-tsx-tsx.md)

## Run the audit

```
fenvyr sightaud path/to/your/project
```
