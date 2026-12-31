# postMessage sent to any site in JavaScript

[Documentation](../README.md) · Audit rules for JavaScript

Rule J006 reads JavaScript files (.js, .mjs, .cjs).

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

## Check your project

```
fenvyr sightaud path/to/your/project --fail-on medium
```

## See also

- [Rule J006](../audit/j006-postmessage-sent-to-any-site.md)
