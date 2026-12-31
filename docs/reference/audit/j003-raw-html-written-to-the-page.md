# J003: Raw HTML written to the page

[Documentation](../README.md) · Audit rules

Raw HTML written to the page.

**Severity:** high. **Weakness:** [CWE-79](../audit/cwe-79.md).

## How to fix it

Use textContent.

## Code the rule reports

```
el.innerHTML = name
```

## Code it accepts

```
el.textContent = name
```

## By language

- [JavaScript](../audit/j003-in-javascript-javascript.md)
- [JSX](../audit/j003-in-jsx-jsx.md)
- [TypeScript](../audit/j003-in-typescript-typescript.md)
- [TSX](../audit/j003-in-tsx-tsx.md)

## Run the audit

```
fenvyr sightaud path/to/your/project
```
