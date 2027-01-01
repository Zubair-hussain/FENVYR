# J002: React inserts raw HTML

[Documentation](../README.md) · Audit rules

React inserts raw HTML.

**Severity:** high. **Weakness:** [CWE-79](../audit/cwe-79.md).

## How to fix it

Render the text normally, or clean it with DOMPurify first.

## Code the rule reports

```
<p dangerouslySetInnerHTML={{__html: x}} />
```

## Code it accepts

```
<p>{x}</p>
```

## By language

- [JavaScript](../audit/j002-in-javascript-javascript.md)
- [JSX](../audit/j002-in-jsx-jsx.md)
- [TypeScript](../audit/j002-in-typescript-typescript.md)
- [TSX](../audit/j002-in-tsx-tsx.md)

## Run the audit

```
fenvyr sightaud path/to/your/project
```
