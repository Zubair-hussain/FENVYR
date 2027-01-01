# V002: Loading this data can run code

[Documentation](../README.md) · Audit rules

Loading this data can run code.

**Severity:** high. **Weakness:** [CWE-502](../audit/cwe-502.md).

## How to fix it

Use JSON, or set an ObjectInputFilter.

## Code the rule reports

```
new ObjectInputStream(in)
```

## Code it accepts

```
new DataInputStream(in)
```

Language: Java.

## Run the audit

```
fenvyr sightaud path/to/your/project
```
