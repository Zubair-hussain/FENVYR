# Formats: JSONC

> Stability: 1.0 - Early development

The `node:formats/jsonc` module parses JSON that can contain comments and
trailing commas, as commonly used for configuration files. Enable it with
[`--experimental-jsonc`][]:

```mjs
import jsonc from 'node:formats/jsonc';
```

```cjs
const jsonc = require('node:formats/jsonc');
```

Loading the module emits an `ExperimentalWarning`.

### `jsonc.parse(text[, reviver])`

* `text` {string} The text to parse.
* `reviver` {Function} As for [`JSON.parse()`][].
* Returns: {any}

Removes `//` line comments, `/* */` block comments and trailing commas from
`text`, then parses the result as [`JSON.parse()`][] does. Comment
markers inside strings are not comments. A trailing comma is a comma that
follows a value and precedes a closing `]` or `}`, possibly with whitespace
or comments in between.

Removed characters are replaced with spaces, and newlines in block comments
are kept, so the positions reported in a `SyntaxError` and the source text
passed to `reviver` match the original `text`. Everything else, including how
`text` is converted to a string and which errors are thrown, is the same as
for [`JSON.parse()`][]. An unterminated block comment throws a `SyntaxError`.

```mjs
import jsonc from 'node:formats/jsonc';

const config = jsonc.parse(`
// Server settings.
{
  "port": 8080,
  /* "host": "0.0.0.0", */
  "tls": true,
}
`);
console.log(config);
// { port: 8080, tls: true }
```

---
Source: Node.js documentation, https://nodejs.org/api/formats.html. Licence: MIT.
