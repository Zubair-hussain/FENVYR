# X004: Password written in the code

[Documentation](../README.md) · Audit rules

Password written in the code.

**Severity:** high. **Weakness:** [CWE-798](../audit/cwe-798.md).

## How to fix it

Load it from the environment or a secret store.

## Code the rule reports

<pre><code>pass<wbr>word = &quot;hunter2hunter&quot;</code></pre>

## Code it accepts

```
password = os.environ["PASSWORD"]
```

## By language

- [C](../audit/x004-in-c-c.md)
- [C++](../audit/x004-in-c-cpp.md)
- [Rust](../audit/x004-in-rust-rust.md)
- [Go](../audit/x004-in-go-go.md)
- [JavaScript](../audit/x004-in-javascript-javascript.md)
- [JSX](../audit/x004-in-jsx-jsx.md)
- [TypeScript](../audit/x004-in-typescript-typescript.md)
- [TSX](../audit/x004-in-tsx-tsx.md)
- [Python](../audit/x004-in-python-python.md)
- [Java](../audit/x004-in-java-java.md)
- [C#](../audit/x004-in-c-csharp.md)
- [Kotlin](../audit/x004-in-kotlin-kotlin.md)
- [Swift](../audit/x004-in-swift-swift.md)
- [PHP](../audit/x004-in-php-php.md)
- [Ruby](../audit/x004-in-ruby-ruby.md)
- [Shell](../audit/x004-in-shell-shell.md)
- [JSON](../audit/x004-in-json-json.md)
- [YAML](../audit/x004-in-yaml-yaml.md)
- [TOML](../audit/x004-in-toml-toml.md)
- [Plain text](../audit/x004-in-plain-text-text.md)

## Run the audit

```
fenvyr sightaud path/to/your/project
```
