# realloc result overwrites the only pointer in C++

[Documentation](../README.md) · Audit rules for C++

Rule C006 reads C++ files (.cc, .cpp, .cxx, .c++, .hpp, .hh, .hxx, .ipp).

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

## Check your project

```
fenvyr sightaud path/to/your/project --fail-on medium
```

## See also

- [Rule C006](../audit/c006-realloc-result-overwrites-the-only-pointer.md)
