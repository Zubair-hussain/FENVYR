# C002: Copy with no size limit

[Documentation](../README.md) · Audit rules

Copy with no size limit.

**Severity:** high. **Weakness:** [CWE-120](../audit/cwe-120.md).

## How to fix it

Use snprintf or strlcpy with the size of the destination.

## Code the rule reports

```
strcpy(a, b);
```

## Code it accepts

```
snprintf(a, sizeof a, "%s", b);
```

## By language

- [C](../audit/c002-in-c-c.md)
- [C++](../audit/c002-in-c-cpp.md)

## Run the audit

```
fenvyr sightaud path/to/your/project
```
