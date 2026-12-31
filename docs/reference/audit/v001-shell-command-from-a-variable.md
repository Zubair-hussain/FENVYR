# V001: Shell command from a variable

[Documentation](../README.md) · Audit rules

Shell command from a variable.

**Severity:** high. **Weakness:** [CWE-78](../audit/cwe-78.md).

## How to fix it

Use ProcessBuilder with separate arguments.

## Code the rule reports

```
Runtime.getRuntime().exec(cmd)
```

## Code it accepts

```
new ProcessBuilder(list)
```

Language: Java.

## Run the audit

```
fenvyr sightaud path/to/your/project
```
