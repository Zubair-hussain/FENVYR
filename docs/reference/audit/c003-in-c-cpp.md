# Format string comes from a variable in C++

[Documentation](../README.md) · Audit rules for C++

Rule C003 reads C++ files (.cc, .cpp, .cxx, .c++, .hpp, .hh, .hxx, .ipp).

**Severity:** high. **Weakness:** [CWE-134](../audit/cwe-134.md).

## How to fix it

Pass the text as an argument: printf(&quot;%s&quot;, text).

## Code the rule reports

```
printf(msg);
```

## Code it accepts

```
printf("%s", msg);
```

## Check your project

```
fenvyr sightaud path/to/your/project --fail-on high
```

## See also

- [Rule C003](../audit/c003-format-string-comes-from-a-variable.md)
