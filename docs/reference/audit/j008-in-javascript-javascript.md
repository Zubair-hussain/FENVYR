# Login token kept in localStorage in JavaScript

[Documentation](../README.md) · Audit rules for JavaScript

Rule J008 reads JavaScript files (.js, .mjs, .cjs).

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

## Check your project

```
fenvyr sightaud path/to/your/project --fail-on medium
```

## See also

- [Rule J008](../audit/j008-login-token-kept-in-localstorage.md)
