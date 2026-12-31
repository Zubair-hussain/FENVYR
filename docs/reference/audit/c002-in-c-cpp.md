# Copy with no size limit in C++

[Documentation](../README.md) · Audit rules for C++

Rule C002 reads C++ files (.cc, .cpp, .cxx, .c++, .hpp, .hh, .hxx, .ipp).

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

## Check your project

```
fenvyr sightaud path/to/your/project --fail-on high
```

## See also

- [Rule C002](../audit/c002-copy-with-no-size-limit.md)
