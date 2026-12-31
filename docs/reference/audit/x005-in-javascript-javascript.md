# MD5 or SHA-1 is broken in JavaScript

[Documentation](../README.md) · Audit rules for JavaScript

Rule X005 reads JavaScript files (.js, .mjs, .cjs).

**Severity:** medium. **Weakness:** [CWE-327](../audit/cwe-327.md).

## How to fix it

Use SHA-256, or argon2 for passwords.

## Code the rule reports

```
hashlib.md5(x)
```

## Code it accepts

```
hashlib.sha256(x)
```

## Check your project

```
fenvyr sightaud path/to/your/project --fail-on medium
```

## See also

- [Rule X005](../audit/x005-md5-or-sha-1-is-broken.md)
