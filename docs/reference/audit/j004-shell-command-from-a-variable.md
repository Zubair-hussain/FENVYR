# J004: Shell command from a variable

[Documentation](../README.md) · Audit rules

Shell command from a variable.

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

## By language

- [JavaScript](../audit/j004-in-javascript-javascript.md)
- [JSX](../audit/j004-in-jsx-jsx.md)
- [TypeScript](../audit/j004-in-typescript-typescript.md)
- [TSX](../audit/j004-in-tsx-tsx.md)

## Run the audit

```
fenvyr sightaud path/to/your/project
```
