# TLS certificate checks are turned off in TypeScript

[Documentation](../README.md) · Audit rules for TypeScript

Rule J007 reads TypeScript files (.ts, .mts, .cts).

**Severity:** high. **Weakness:** [CWE-295](../audit/cwe-295.md).

## How to fix it

Remove it, and add your own CA if you need one.

## Code the rule reports

```
{ rejectUnauthorized: false }
```

## Code it accepts

```
{ rejectUnauthorized: true }
```

## Check your project

```
fenvyr sightaud path/to/your/project --fail-on high
```

## See also

- [Rule J007](../audit/j007-tls-certificate-checks-are-turned-off.md)
