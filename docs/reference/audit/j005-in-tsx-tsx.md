# Math.random used for something secret in TSX

[Documentation](../README.md) · Audit rules for TSX

Rule J005 reads TSX files (.tsx).

**Severity:** medium. **Weakness:** [CWE-338](../audit/cwe-338.md).

## How to fix it

Use crypto.randomUUID or crypto.getRandomValues.

## Code the rule reports

```
const token = Math.random()
```

## Code it accepts

```
const jitter = Math.random()
```

## Check your project

```
fenvyr sightaud path/to/your/project --fail-on medium
```

## See also

- [Rule J005](../audit/j005-math-random-used-for-something-secret.md)
