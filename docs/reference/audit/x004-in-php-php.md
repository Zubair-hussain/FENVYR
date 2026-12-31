# Password written in the code in PHP

[Documentation](../README.md) · Audit rules for PHP

Rule X004 reads PHP files (.php).

**Severity:** high. **Weakness:** [CWE-798](../audit/cwe-798.md).

## How to fix it

Load it from the environment or a secret store.

## Code the rule reports

<pre><code>pass<wbr>word = &quot;hunter2hunter&quot;</code></pre>

## Code it accepts

```
password = os.environ["PASSWORD"]
```

## Check your project

```
fenvyr sightaud path/to/your/project --fail-on high
```

## See also

- [Rule X004](../audit/x004-password-written-in-the-code.md)
