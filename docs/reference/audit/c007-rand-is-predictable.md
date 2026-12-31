# C007: rand() is predictable

[Documentation](../README.md) · Audit rules

rand() is predictable.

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

## By language

- [C](../audit/c007-in-c-c.md)
- [C++](../audit/c007-in-c-cpp.md)

## Run the audit

```
fenvyr sightaud path/to/your/project
```
