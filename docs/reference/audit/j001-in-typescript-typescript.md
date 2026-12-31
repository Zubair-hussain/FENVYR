# Runs text as code in TypeScript

[Documentation](../README.md) · Audit rules for TypeScript

Rule J001 reads TypeScript files (.ts, .mts, .cts).

**Severity:** high. **Weakness:** [CWE-95](../audit/cwe-95.md).

## How to fix it

Use JSON.parse or a lookup table.

## Code the rule reports

```
eval(input)
```

## Code it accepts

```
model.eval(input)
```

## Check your project

```
fenvyr sightaud path/to/your/project --fail-on high
```

## See also

- [Rule J001](../audit/j001-runs-text-as-code.md)
