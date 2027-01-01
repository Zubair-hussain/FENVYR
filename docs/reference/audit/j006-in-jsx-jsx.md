# postMessage sent to any site in JSX

[Documentation](../README.md) · Audit rules for JSX

Rule J006 reads JSX files (.jsx).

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
