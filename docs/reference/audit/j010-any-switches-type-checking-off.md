# J010: `any` switches type checking off

[Documentation](../README.md) · Audit rules

`any` switches type checking off.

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

## By language

- [TypeScript](../audit/j010-in-typescript-typescript.md)
- [TSX](../audit/j010-in-tsx-tsx.md)

## Run the audit

```
fenvyr sightaud path/to/your/project
```
