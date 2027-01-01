# `any` switches type checking off in TSX

[Documentation](../README.md) · Audit rules for TSX

Rule J010 reads TSX files (.tsx).

**Severity:** low. **Weakness:** [CWE-704](../audit/cwe-704.md).

## How to fix it

Use unknown and narrow it, or write the real type.

## Code the rule reports

```
let x: any = 1
```

## Code it accepts

```
let x: unknown = 1
```

## Check your project

```
fenvyr sightaud path/to/your/project --fail-on low
```

## See also

- [Rule J010](../audit/j010-any-switches-type-checking-off.md)
