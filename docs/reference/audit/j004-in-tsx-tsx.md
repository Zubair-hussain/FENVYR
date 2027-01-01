# Shell command from a variable in TSX

[Documentation](../README.md) · Audit rules for TSX

Rule J004 reads TSX files (.tsx).

**Severity:** high. **Weakness:** [CWE-78](../audit/cwe-78.md).

## How to fix it

Use execFile or spawn with an argument list.

## Code the rule reports

```
execSync(`rm ${dir}`)
```

## Code it accepts

```
execFile('rm', [dir])
```

## Check your project

```
fenvyr sightaud path/to/your/project --fail-on high
```

## See also

- [Rule J004](../audit/j004-shell-command-from-a-variable.md)
