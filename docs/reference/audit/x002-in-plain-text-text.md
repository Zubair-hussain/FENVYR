# Private key in the project in Plain text

[Documentation](../README.md) · Audit rules for Plain text

Rule X002 reads Plain text files (.txt, .env, .ini, .cfg, .conf, .properties).

**Severity:** critical. **Weakness:** [CWE-798](../audit/cwe-798.md).

## How to fix it

Remove it, replace the key, and clean the git history.

## Code the rule reports

<pre><code>k = &quot;-----BEGIN RSA PRIV<wbr>ATE KEY-----&quot;</code></pre>

## Code it accepts

```
k = "-----BEGIN PUBLIC KEY-----"
```

## Check your project

```
fenvyr sightaud path/to/your/project --fail-on critical
```

## See also

- [Rule X002](../audit/x002-private-key-in-the-project.md)
