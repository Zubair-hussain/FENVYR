# H002: Request data printed without escaping

[Documentation](../README.md) · Audit rules

Request data printed without escaping.

**Severity:** high. **Weakness:** [CWE-79](../audit/cwe-79.md).

## How to fix it

Wrap it in htmlspecialchars.

## Code the rule reports

```
echo $_GET['q'];
```

## Code it accepts

```
echo htmlspecialchars($_GET['q']);
```

Language: PHP.

## Run the audit

```
fenvyr sightaud path/to/your/project
```
