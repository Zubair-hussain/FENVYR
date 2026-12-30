# SQLite: Type conversion between JavaScript and SQLite

When Node.js writes to or reads from SQLite, it is necessary to convert between
JavaScript data types and SQLite's [data types][]. Because JavaScript supports
more data types than SQLite, only a subset of JavaScript types are supported.
Attempting to write an unsupported data type to SQLite will result in an
exception.

| Storage class | JavaScript to SQLite                                            | SQLite to JavaScript                  |
| ------------- | --------------------------------------------------------------- | ------------------------------------- |
| `NULL`        | {null} or {undefined}                                           | {null}                                |
| `INTEGER`     | {bigint} or {boolean}                                           | {number} or {bigint} _(configurable)_ |
| `REAL`        | {number}                                                        | {number}                              |
| `TEXT`        | {string}                                                        | {string}                              |
| `BLOB`        | {TypedArray}, {DataView}, {ArrayBuffer}, or {SharedArrayBuffer} | {Uint8Array}                          |

A {number} is always written as `REAL`, even when it has no fractional part;
see [Writing numbers and BigInts][].

Booleans are written as the `INTEGER` values `1` and `0`. Like any other
`INTEGER` value, they are read back as {number} by default, or as {bigint}
values (`1n` and `0n`) when reading BigInts is enabled. Writing a {bigint} that
does not fit in a signed 64-bit integer throws an `ERR_INVALID_ARG_VALUE`
error.

`undefined` is written as `NULL`, so passing it explicitly is equivalent to
omitting a named parameter. `NULL` always reads back as {null}, never
`undefined`.

APIs that read values from SQLite have a configuration option that determines
whether `INTEGER` values are converted to `number` or `bigint` in JavaScript,
such as the `readBigInts` option for statements and the `useBigIntArguments`
option for user-defined functions. If Node.js reads an `INTEGER` value from
SQLite that is outside the JavaScript [safe integer][] range, and the option to
read BigInts is not enabled, then an `ERR_OUT_OF_RANGE` error will be thrown.

### Writing numbers and BigInts

A {number} is always written as `REAL`, even when it has no fractional part,
because every JavaScript {number} is a double. Use a {bigint} to write
`INTEGER`:

```js
const database = new Database(':memory:');

console.log(database.prepare('SELECT typeof(?) AS type').get(3));
// Prints: [Object: null prototype] { type: 'real' }
console.log(database.prepare('SELECT typeof(?) AS type').get(3n));
// Prints: [Object: null prototype] { type: 'integer' }
```

This distinction keeps the mapping between the two languages unambiguous: it is
what makes it possible to write a `REAL` such as `3.0`, which would otherwise be
indistinguishable from the `INTEGER` `3`.

Most of the time the distinction does not matter, because a column's [type
affinity][] converts the value on the way in. Writing the {number} `3` to a
column declared `INTEGER` stores the `INTEGER` `3`. It matters when no affinity
applies, such as a column declared `TEXT`, a column declared without a type, or
an expression:

```js
const database = new Database(':memory:');
database.exec('CREATE TABLE users(id TEXT, name TEXT)');
database.exec("INSERT INTO users VALUES ('3', 'Alice')");

const query = database.prepare('SELECT name FROM users WHERE id = ?');

// The number 3 is REAL, so it compares as '3.0' and does not match.
console.log(query.get(3));
// Prints: undefined
console.log(query.get(3n));
// Prints: [Object: null prototype] { name: 'Alice' }
```

---
Source: Node.js documentation, https://nodejs.org/api/sqlite.html. Licence: MIT.
