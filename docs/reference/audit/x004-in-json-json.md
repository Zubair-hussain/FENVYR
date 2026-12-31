# Password written in the code in JSON

[Documentation](../README.md) · Audit rules for JSON

Rule X004 reads JSON files (.json).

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
