# Link opens a new tab without rel in TypeScript

[Documentation](../README.md) · Audit rules for TypeScript

Rule J009 reads TypeScript files (.ts, .mts, .cts).

**Severity:** low. **Weakness:** [CWE-1021](../audit/cwe-1021.md).

## How to fix it

Add rel=&quot;noopener noreferrer&quot;.

## Code the rule reports

```
<a target="_blank" href={u}>
```

## Code it accepts

```
<a target="_blank" rel="noopener" href={u}>
```

## Check your project

```
fenvyr sightaud path/to/your/project --fail-on low
```

## See also

- [Rule J009](../audit/j009-link-opens-a-new-tab-without-rel.md)
