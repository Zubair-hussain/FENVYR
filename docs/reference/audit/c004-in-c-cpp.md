# Runs a shell command in C++

[Documentation](../README.md) · Audit rules for C++

Rule C004 reads C++ files (.cc, .cpp, .cxx, .c++, .hpp, .hh, .hxx, .ipp).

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

## Check your project

```
fenvyr sightaud path/to/your/project --fail-on high
```

## See also

- [Rule C004](../audit/c004-runs-a-shell-command.md)
