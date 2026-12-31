# Any website can call this API in JavaScript

[Documentation](../README.md) · Audit rules for JavaScript

Rule X006 reads JavaScript files (.js, .mjs, .cjs).

**Severity:** medium. **Weakness:** [CWE-942](../audit/cwe-942.md).

## How to fix it

List the sites that are allowed.

## Code the rule reports

```
h.set('Access-Control-Allow-Origin', '*')
```

## Code it accepts

```
h.set('Access-Control-Allow-Origin', site)
```

## Check your project

```
fenvyr sightaud path/to/your/project --fail-on medium
```

## See also

- [Rule X006](../audit/x006-any-website-can-call-this-api.md)
