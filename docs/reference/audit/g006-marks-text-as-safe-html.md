# G006: Marks text as safe HTML

[Documentation](../README.md) · Audit rules

Marks text as safe HTML.

**Severity:** medium. **Weakness:** [CWE-79](../audit/cwe-79.md).

## How to fix it

Let html/template escape it.

## Code the rule reports

```
template.HTML(body)
```

## Code it accepts

```
template.New(name)
```

Language: Go.

## Run the audit

```
fenvyr sightaud path/to/your/project
```
