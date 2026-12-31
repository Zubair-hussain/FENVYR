# C001: gets() cannot limit how much it reads

[Documentation](../README.md) · Audit rules

gets() cannot limit how much it reads.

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

## By language

- [C](../audit/c001-in-c-c.md)
- [C++](../audit/c001-in-c-cpp.md)

## Run the audit

```
fenvyr sightaud path/to/your/project
```
