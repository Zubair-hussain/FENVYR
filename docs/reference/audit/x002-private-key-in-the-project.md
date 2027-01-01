# X002: Private key in the project

[Documentation](../README.md) · Audit rules

Private key in the project.

**Severity:** critical. **Weakness:** [CWE-798](../audit/cwe-798.md).

## How to fix it

Remove it, replace the key, and clean the git history.

## Code the rule reports

<pre><code>k = &quot;-----BEGIN RSA PRIV<wbr>ATE KEY-----&quot;</code></pre>

## Code it accepts

```
k = "-----BEGIN PUBLIC KEY-----"
```

## By language

- [C](../audit/x002-in-c-c.md)
- [C++](../audit/x002-in-c-cpp.md)
- [Rust](../audit/x002-in-rust-rust.md)
- [Go](../audit/x002-in-go-go.md)
- [JavaScript](../audit/x002-in-javascript-javascript.md)
- [JSX](../audit/x002-in-jsx-jsx.md)
- [TypeScript](../audit/x002-in-typescript-typescript.md)
- [TSX](../audit/x002-in-tsx-tsx.md)
- [Python](../audit/x002-in-python-python.md)
- [Java](../audit/x002-in-java-java.md)
- [C#](../audit/x002-in-c-csharp.md)
- [Kotlin](../audit/x002-in-kotlin-kotlin.md)
- [Swift](../audit/x002-in-swift-swift.md)
- [PHP](../audit/x002-in-php-php.md)
- [Ruby](../audit/x002-in-ruby-ruby.md)
- [Shell](../audit/x002-in-shell-shell.md)
- [JSON](../audit/x002-in-json-json.md)
- [YAML](../audit/x002-in-yaml-yaml.md)
- [TOML](../audit/x002-in-toml-toml.md)
- [Plain text](../audit/x002-in-plain-text-text.md)

## Run the audit

```
fenvyr sightaud path/to/your/project
```
