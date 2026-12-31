# React inserts raw HTML in TypeScript

[Documentation](../README.md) · Audit rules for TypeScript

Rule J002 reads TypeScript files (.ts, .mts, .cts).

**Severity:** high. **Weakness:** [CWE-79](../audit/cwe-79.md).

## How to fix it

Render the text normally, or clean it with DOMPurify first.

## Code the rule reports

```
<p dangerouslySetInnerHTML={{__html: x}} />
```

## Code it accepts

```
<p>{x}</p>
```

## Check your project

```
fenvyr sightaud path/to/your/project --fail-on high
```

## See also

- [Rule J002](../audit/j002-react-inserts-raw-html.md)
