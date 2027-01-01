# H001: Runs text as code or a command

[Documentation](../README.md) · Audit rules

Runs text as code or a command.

**Severity:** high. **Weakness:** [CWE-95](../audit/cwe-95.md).

## How to fix it

Use a fixed list of actions.

## Code the rule reports

```
eval($x);
```

## Code it accepts

```
$this->system($x);
```

Language: PHP.

## Run the audit

```
fenvyr sightaud path/to/your/project
```
