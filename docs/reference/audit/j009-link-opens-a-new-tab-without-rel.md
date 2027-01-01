# J009: Link opens a new tab without rel

[Documentation](../README.md) · Audit rules

Link opens a new tab without rel.

**Severity:** low. **Weakness:** [CWE-1021](../audit/cwe-1021.md).

## How to fix it

Add rel=&quot;noopener noreferrer&quot;.

## Code the rule reports

```
<a target="_blank" href={u}>
```

## Code it accepts

```
<a target="_blank" rel="noopener" href={u}>
```

## By language

- [JavaScript](../audit/j009-in-javascript-javascript.md)
- [JSX](../audit/j009-in-jsx-jsx.md)
- [TypeScript](../audit/j009-in-typescript-typescript.md)
- [TSX](../audit/j009-in-tsx-tsx.md)

## Run the audit

```
fenvyr sightaud path/to/your/project
```
