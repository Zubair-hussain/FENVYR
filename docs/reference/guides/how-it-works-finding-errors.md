# Finding errors

[Documentation](../README.md) · How it works

`engine/src/diag.rs`

<table><tr><th>Order</th><th>Method</th><th>Runs</th></tr><tr><td>1</td><td>Built-in checks: unclosed brackets, strings and comments, and mistakes in JSON files</td><td>Always</td></tr><tr><td>2</td><td>Syntax parsers: Node.js and Python parse the file without running it, clang or gcc with <code>-fsyntax-only</code>, javac</td><td>If installed</td></tr><tr><td>3</td><td>Full builds: <code>cargo check</code>, <code>go build</code> and <code>go vet</code>, <code>tsc</code></td><td>If installed, and you trusted the folder</td></tr><tr><td>4</td><td>A command of yours, such as your tests</td><td>When you ask with <code>/fix run</code></td></tr></table>

The model is **not** asked to find errors. Small models report problems that are not there, and a compiler does not.

[Source of this page: docs/HOW_IT_WORKS.md](https://github.com/Zubair-hussain/FENVYR/blob/main/docs/HOW_IT_WORKS.md)
