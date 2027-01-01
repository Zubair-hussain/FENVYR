# G002: TLS certificate checks are turned off

[Documentation](../README.md) · Audit rules

TLS certificate checks are turned off.

**Severity:** high. **Weakness:** [CWE-295](../audit/cwe-295.md).

## How to fix it

Remove it, and add your own CA to RootCAs if you need one.

## Code the rule reports

```
InsecureSkipVerify: true
```

## Code it accepts

```
InsecureSkipVerify: false
```

Language: Go.

## Run the audit

```
fenvyr sightaud path/to/your/project
```
