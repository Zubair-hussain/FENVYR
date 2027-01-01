# rand() is predictable in C++

[Documentation](../README.md) · Audit rules for C++

Rule C007 reads C++ files (.cc, .cpp, .cxx, .c++, .hpp, .hh, .hxx, .ipp).

**Severity:** medium. **Weakness:** [CWE-338](../audit/cwe-338.md).

## How to fix it

Use getrandom, arc4random or std::random_device for anything secret.

## Code the rule reports

```
int k = rand();
```

## Code it accepts

```
int k = grand();
```

## Check your project

```
fenvyr sightaud path/to/your/project --fail-on medium
```

## See also

- [Rule C007](../audit/c007-rand-is-predictable.md)
