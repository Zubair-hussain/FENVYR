# Service key in the project in Plain text

[Documentation](../README.md) · Audit rules for Plain text

Rule X003 reads Plain text files (.txt, .env, .ini, .cfg, .conf, .properties).

**Severity:** critical. **Weakness:** [CWE-798](../audit/cwe-798.md).

## How to fix it

Remove it, replace the key, and load it from the environment.

## Code the rule reports

<pre><code>k = &quot;AKIA<wbr>ABCDEFGHIJKLMNOP&quot;</code></pre>

## Code it accepts

```
k = "AKIA"
```

## Check your project

```
fenvyr sightaud path/to/your/project --fail-on critical
```

## See also

- [Rule X003](../audit/x003-service-key-in-the-project.md)
