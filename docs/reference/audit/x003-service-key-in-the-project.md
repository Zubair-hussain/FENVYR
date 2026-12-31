# X003: Service key in the project

[Documentation](../README.md) · Audit rules

Service key in the project.

**Severity:** critical. **Weakness:** [CWE-798](../audit/cwe-798.md).

## How to fix it

Remove it, replace the key, and load it from the environment.

## Code the rule reports

<pre><code>k = &quot;AKIA<wbr>ABCDEFGHIJKLMNOP&quot;</code></pre>

## Code it accepts

```
k = "AKIA"
```

## By language

- [C](../audit/x003-in-c-c.md)
- [C++](../audit/x003-in-c-cpp.md)
- [Rust](../audit/x003-in-rust-rust.md)
- [Go](../audit/x003-in-go-go.md)
- [JavaScript](../audit/x003-in-javascript-javascript.md)
- [JSX](../audit/x003-in-jsx-jsx.md)
- [TypeScript](../audit/x003-in-typescript-typescript.md)
- [TSX](../audit/x003-in-tsx-tsx.md)
- [Python](../audit/x003-in-python-python.md)
- [Java](../audit/x003-in-java-java.md)
- [C#](../audit/x003-in-c-csharp.md)
- [Kotlin](../audit/x003-in-kotlin-kotlin.md)
- [Swift](../audit/x003-in-swift-swift.md)
- [PHP](../audit/x003-in-php-php.md)
- [Ruby](../audit/x003-in-ruby-ruby.md)
- [Shell](../audit/x003-in-shell-shell.md)
- [JSON](../audit/x003-in-json-json.md)
- [YAML](../audit/x003-in-yaml-yaml.md)
- [TOML](../audit/x003-in-toml-toml.md)
- [Plain text](../audit/x003-in-plain-text-text.md)

## Run the audit

```
fenvyr sightaud path/to/your/project
```
