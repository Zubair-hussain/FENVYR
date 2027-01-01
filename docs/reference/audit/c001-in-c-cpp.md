# gets() cannot limit how much it reads in C++

[Documentation](../README.md) · Audit rules for C++

Rule C001 reads C++ files (.cc, .cpp, .cxx, .c++, .hpp, .hh, .hxx, .ipp).

**Severity:** high. **Weakness:** [CWE-242](../audit/cwe-242.md).

## How to fix it

Use fgets(buf, sizeof buf, stdin).

## Code the rule reports

```
gets(buf);
```

## Code it accepts

```
fgets(buf, 10, stdin);
```

## Check your project

```
fenvyr sightaud path/to/your/project --fail-on high
```

## See also

- [Rule C001](../audit/c001-gets-cannot-limit-how-much-it-reads.md)
