# C003: Format string comes from a variable

[Documentation](../README.md) · Audit rules

Format string comes from a variable.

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

## By language

- [C](../audit/c003-in-c-c.md)
- [C++](../audit/c003-in-c-cpp.md)

## Run the audit

```
fenvyr sightaud path/to/your/project
```
