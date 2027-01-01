# Allocation size may overflow in C++

[Documentation](../README.md) · Audit rules for C++

Rule C009 reads C++ files (.cc, .cpp, .cxx, .c++, .hpp, .hh, .hxx, .ipp).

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

## Check your project

```
fenvyr sightaud path/to/your/project --fail-on low
```

## See also

- [Rule C009](../audit/c009-allocation-size-may-overflow.md)
