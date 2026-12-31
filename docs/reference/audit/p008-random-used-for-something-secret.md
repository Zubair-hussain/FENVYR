# P008: random used for something secret

[Documentation](../README.md) · Audit rules

random used for something secret.

**Severity:** medium. **Weakness:** [CWE-338](../audit/cwe-338.md).

## How to fix it

Use the secrets module.

## Code the rule reports

```
token = random.randint(0, 9)
```

## Code it accepts

```
token = secrets.token_hex()
```

Language: Python.

## Run the audit

```
fenvyr sightaud path/to/your/project
```
