# S001: Downloads a script and runs it

[Documentation](../README.md) · Audit rules

Downloads a script and runs it.

**Severity:** high. **Weakness:** [CWE-494](../audit/cwe-494.md).

## How to fix it

Download it, check its hash, then run it.

## Code the rule reports

```
curl https://x.sh | sh
```

## Code it accepts

```
curl -o x.sh https://x.sh
```

Language: Shell.

## Run the audit

```
fenvyr sightaud path/to/your/project
```
