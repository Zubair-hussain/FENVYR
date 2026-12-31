# scanf %s has no width limit in C++

[Documentation](../README.md) · Audit rules for C++

Rule C005 reads C++ files (.cc, .cpp, .cxx, .c++, .hpp, .hh, .hxx, .ipp).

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

## Check your project

```
fenvyr sightaud path/to/your/project --fail-on medium
```

## See also

- [Rule C005](../audit/c005-scanf-s-has-no-width-limit.md)
