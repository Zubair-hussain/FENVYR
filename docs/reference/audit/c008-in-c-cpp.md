# Predictable temporary file name in C++

[Documentation](../README.md) · Audit rules for C++

Rule C008 reads C++ files (.cc, .cpp, .cxx, .c++, .hpp, .hh, .hxx, .ipp).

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

## Check your project

```
fenvyr sightaud path/to/your/project --fail-on medium
```

## See also

- [Rule C008](../audit/c008-predictable-temporary-file-name.md)
