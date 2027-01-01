# C006: realloc result overwrites the only pointer

[Documentation](../README.md) · Audit rules

realloc result overwrites the only pointer.

**Severity:** medium. **Weakness:** [CWE-401](../audit/cwe-401.md).

## How to fix it

Store it in a temporary first, or the memory leaks when realloc fails.

## Code the rule reports

```
p = realloc(p, n);
```

## Code it accepts

```
t = realloc(p, n);
```

## By language

- [C](../audit/c006-in-c-c.md)
- [C++](../audit/c006-in-c-cpp.md)

## Run the audit

```
fenvyr sightaud path/to/your/project
```
