# C004: Runs a shell command

[Documentation](../README.md) · Audit rules

Runs a shell command.

**Severity:** high. **Weakness:** [CWE-78](../audit/cwe-78.md).

## How to fix it

Use execve or posix_spawn with a fixed program and an argument list.

## Code the rule reports

```
system(cmd);
```

## Code it accepts

```
system("clear");
```

## By language

- [C](../audit/c004-in-c-c.md)
- [C++](../audit/c004-in-c-cpp.md)

## Run the audit

```
fenvyr sightaud path/to/your/project
```
