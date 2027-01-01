# C008: Predictable temporary file name

[Documentation](../README.md) · Audit rules

Predictable temporary file name.

**Severity:** medium. **Weakness:** [CWE-377](../audit/cwe-377.md).

## How to fix it

Use mkstemp.

## Code the rule reports

```
tmpnam(b);
```

## Code it accepts

```
mkstemp(b);
```

## By language

- [C](../audit/c008-in-c-c.md)
- [C++](../audit/c008-in-c-cpp.md)

## Run the audit

```
fenvyr sightaud path/to/your/project
```
