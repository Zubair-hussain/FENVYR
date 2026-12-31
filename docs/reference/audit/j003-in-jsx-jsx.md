# Raw HTML written to the page in JSX

[Documentation](../README.md) · Audit rules for JSX

Rule J003 reads JSX files (.jsx).

**Severity:** high. **Weakness:** [CWE-79](../audit/cwe-79.md).

## How to fix it

Use textContent.

## Code the rule reports

```
el.innerHTML = name
```

## Code it accepts

```
el.textContent = name
```

## Check your project

```
fenvyr sightaud path/to/your/project --fail-on high
```

## See also

- [Rule J003](../audit/j003-raw-html-written-to-the-page.md)
