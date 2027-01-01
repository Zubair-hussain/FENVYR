# C005: scanf %s has no width limit

[Documentation](../README.md) · Audit rules

scanf %s has no width limit.

**Severity:** medium. **Weakness:** [CWE-120](../audit/cwe-120.md).

## How to fix it

Give a width one smaller than the buffer, such as %63s.

## Code the rule reports

```
scanf("%s", buf);
```

## Code it accepts

```
scanf("%63s", buf);
```

## By language

- [C](../audit/c005-in-c-c.md)
- [C++](../audit/c005-in-c-cpp.md)

## Run the audit

```
fenvyr sightaud path/to/your/project
```
