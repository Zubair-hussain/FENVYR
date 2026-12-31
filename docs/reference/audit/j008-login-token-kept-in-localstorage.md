# J008: Login token kept in localStorage

[Documentation](../README.md) · Audit rules

Login token kept in localStorage.

**Severity:** medium. **Weakness:** [CWE-922](../audit/cwe-922.md).

## How to fix it

Any script on the page can read it. Use an HttpOnly cookie.

## Code the rule reports

```
localStorage.setItem('token', t)
```

## Code it accepts

```
localStorage.setItem('theme', t)
```

## By language

- [JavaScript](../audit/j008-in-javascript-javascript.md)
- [JSX](../audit/j008-in-jsx-jsx.md)
- [TypeScript](../audit/j008-in-typescript-typescript.md)
- [TSX](../audit/j008-in-tsx-tsx.md)

## Run the audit

```
fenvyr sightaud path/to/your/project
```
