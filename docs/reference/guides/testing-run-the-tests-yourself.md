# Run the tests yourself

[Documentation](../README.md) · Testing

<table><tr><th>Part</th><th>Command</th></tr><tr><td>Engine</td><td><code>cd engine &amp;&amp; cargo test</code></td></tr><tr><td>Interface</td><td><code>cd ui &amp;&amp; go test ./...</code></td></tr><tr><td>The programs together</td><td><code>sh scripts/try.sh</code></td></tr><tr><td>Website</td><td><code>node site/build.mjs &amp;&amp; python site/test.py</code></td></tr></table>

Each change also goes through these tests on Windows, macOS and Ubuntu, and through [Fenvyr's own security audit](https://github.com/Zubair-hussain/FENVYR/blob/main/.github/workflows/security.yml).

[Source of this page: docs/TESTING.md](https://github.com/Zubair-hussain/FENVYR/blob/main/docs/TESTING.md)
