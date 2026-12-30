# Formats: JSON5

> Stability: 1.0 - Early development

The `node:formats/json5` module reads and writes [JSON5][], a superset of JSON
with comments, unquoted keys, single-quoted strings, trailing commas,
hexadecimal numbers, `Infinity` and `NaN`. Enable it with
[`--experimental-json5`][]:

```mjs
import json5 from 'node:formats/json5';
```

```cjs
const json5 = require('node:formats/json5');
```

Loading the module emits an `ExperimentalWarning`.

### `json5.parse(text[, reviver])`

* `text` {string} The text to parse.
* `reviver` {Function} As for [`JSON.parse()`][].
* Returns: {any}

Parses `text` as [JSON5][] version 1.0.0. `text` is converted to a string as
[`JSON.parse()`][] does. Objects are plain objects and arrays are arrays, as
with [`JSON.parse()`][]: when a key repeats, the last value wins, and a
`__proto__` key is an own property.

A `reviver` is called as [`JSON.parse()`][] calls it, except that it does not
receive the source text of primitive values as a third argument.

Unquoted keys follow the ECMAScript 5.1 rules for identifier names. In a
Node.js built without [Intl][] support, every character outside of ASCII that
is not whitespace is accepted in an unquoted key.

```mjs
import json5 from 'node:formats/json5';

const config = json5.parse(`
// Server settings.
{
  port: 0x1F90,
  host: 'localhost',
  timeouts: [.5, 2, Infinity,],
}
`);
console.log(config);
// { port: 8080, host: 'localhost', timeouts: [ 0.5, 2, Infinity ] }
```

Invalid text throws an [`ERR_INVALID_JSON5`][] `SyntaxError` that names the
problem and its line and column, counted in characters. Nesting deeper than
1000 levels is invalid.

### `json5.stringify(value[, replacer[, space]])`

### `json5.stringify(value[, options])`

* `value` {any} The value to convert.
* `replacer` {Function|Array} As for [`JSON.stringify()`][].
* `space` {string|number} As for [`JSON.stringify()`][].
* `options` {Object}
  * `replacer` {Function|Array} As for [`JSON.stringify()`][].
  * `space` {string|number} As for [`JSON.stringify()`][].
  * `quote` {string} The quote for every string, `'` or `"`. By default, each
    string uses the quote that needs fewer escapes, and `'` when both need the
    same number.
* Returns: {string|undefined}

Converts `value` to [JSON5][] text. The values are chosen as
[`JSON.stringify()`][] chooses them, with these differences:

* An object's `toJSON5()` method is used in preference to `toJSON()`.
* `NaN`, `Infinity` and `-Infinity` are written as such, instead of `null`.
* Keys that are identifier names are not quoted.
* Strings are quoted as described for the `quote` option. Control characters
  use the escapes `\b`, `\f`, `\n`, `\r`, `\t`, `\v`, `\0` and `\xXX`.
* With `space`, each element of a non-empty object or array is followed by a
  comma, including the last one.

A circular structure throws a `TypeError`. So does a `BigInt` that is not
replaced by a `toJSON5()` or `toJSON()` method or by the `replacer`.

```mjs
import json5 from 'node:formats/json5';

console.log(json5.stringify({ 'port': 8080, 'log-level': 'info', 'ratio': NaN }));
// {port:8080,'log-level':'info',ratio:NaN}

console.log(json5.stringify({ name: "it's", tags: ['a'] }, null, 2));
// {
//   name: "it's",
//   tags: [
//     'a',
//   ],
// }
```

A `replacer` can write `BigInt` values as strings or numbers, without
changing `BigInt.prototype`:

```mjs
import json5 from 'node:formats/json5';

const stats = { files: 12, bytes: 9007199254740993n };

try {
  json5.stringify(stats);
} catch (err) {
  console.log(err.message);
  // Do not know how to serialize a BigInt
}

console.log(json5.stringify(stats, (key, value) =>
  (typeof value === 'bigint' ? value.toString() : value)));
// {files:12,bytes:'9007199254740993'}

// A toJSON5() method is used in preference to toJSON().
const size = {
  bytes: 1536n,
  toJSON5() { return Number(this.bytes); },
};
console.log(json5.stringify({ size }));
// {size:1536}
```

---
Source: Node.js documentation, https://nodejs.org/api/formats.html. Licence: MIT.
