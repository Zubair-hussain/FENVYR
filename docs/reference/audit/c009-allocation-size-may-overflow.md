# C009: Allocation size may overflow

[Documentation](../README.md) · Audit rules

Allocation size may overflow.

**Severity:** low. **Weakness:** [CWE-190](../audit/cwe-190.md).

## How to fix it

Use calloc(count, size), which checks the multiplication.

## Code the rule reports

```
malloc(n * size);
```

## Code it accepts

```
calloc(n, size);
```

## By language

- [C](../audit/c009-in-c-c.md)
- [C++](../audit/c009-in-c-cpp.md)

## Run the audit

```
fenvyr sightaud path/to/your/project
```
