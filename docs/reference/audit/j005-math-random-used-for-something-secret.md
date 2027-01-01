# J005: Math.random used for something secret

[Documentation](../README.md) · Audit rules

Math.random used for something secret.

**Severity:** medium. **Weakness:** [CWE-338](../audit/cwe-338.md).

## How to fix it

Use crypto.randomUUID or crypto.getRandomValues.

## Code the rule reports

```
const token = Math.random()
```

## Code it accepts

```
const jitter = Math.random()
```

## By language

- [JavaScript](../audit/j005-in-javascript-javascript.md)
- [JSX](../audit/j005-in-jsx-jsx.md)
- [TypeScript](../audit/j005-in-typescript-typescript.md)
- [TSX](../audit/j005-in-tsx-tsx.md)

## Run the audit

```
fenvyr sightaud path/to/your/project
```
