# J006: postMessage sent to any site

[Documentation](../README.md) · Audit rules

postMessage sent to any site.

**Severity:** medium. **Weakness:** [CWE-346](../audit/cwe-346.md).

## How to fix it

Name the exact target origin.

## Code the rule reports

```
w.postMessage(d, '*')
```

## Code it accepts

```
w.postMessage(d, 'https://a.com')
```

## By language

- [JavaScript](../audit/j006-in-javascript-javascript.md)
- [JSX](../audit/j006-in-jsx-jsx.md)
- [TypeScript](../audit/j006-in-typescript-typescript.md)
- [TSX](../audit/j006-in-tsx-tsx.md)

## Run the audit

```
fenvyr sightaud path/to/your/project
```
