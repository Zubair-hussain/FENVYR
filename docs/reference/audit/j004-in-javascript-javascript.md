# Shell command from a variable in JavaScript

[Documentation](../README.md) · Audit rules for JavaScript

Rule J004 reads JavaScript files (.js, .mjs, .cjs).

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
