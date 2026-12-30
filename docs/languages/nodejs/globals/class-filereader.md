# Global objects: Class: FileReader

> Stability: 1.1 - Active development. Enable this API with the
> [`--experimental-fileapi`][] CLI flag.

An implementation of {FileReader} from the [File API][]. `readAsArrayBuffer()`,
`readAsBinaryString()`, `readAsText()`, and `readAsDataURL()` read a {Blob}
asynchronously and report the result through `loadstart`, `progress`, `load`,
`abort`, `error`, and `loadend` events. `readyState` is `FileReader.EMPTY`
(`0`), `FileReader.LOADING` (`1`), or `FileReader.DONE` (`2`).

`FileReader` and `FileReaderSync` are not integrated with [`node:fs`][] or
[`node:vfs`][]. They read {Blob} and {File} objects only, and do not accept
paths, file descriptors, or {FileHandle} objects. A {File} is not tied to a
file on disk. To read a file through these APIs, first create a file-backed
{Blob} with [`fs.openAsBlob()`][]. To read a file without them, use
[`fsPromises.readFile()`][].

```js
const { openAsBlob } = require('node:fs');

(async () => {
  const blob = await openAsBlob(__filename);
  const reader = new FileReader();
  reader.onload = () => console.log(reader.result.length);
  reader.readAsText(blob);
})();
```

`readAsDataURL()` produces a base64 `data:` URL. When the blob's type is the
empty string, the URL has no media type (`data:;base64,...`). Chrome and
Firefox use `application/octet-stream` in that case. `#`, `?`, `%`, `,`, and
whitespace in a media type are percent-encoded so the result stays one URL that
[`fetch()`][] reads back to the blob's bytes.

`readAsText()` follows {TextDecoder} for the chosen encoding, including its
ICU requirement. Labels that the Encoding Standard maps to the replacement
encoding, such as `'iso-2022-kr'`, decode to U+FFFD when the input is not
empty.

```js
const reader = new FileReader();
reader.addEventListener('load', () => {
  console.log(reader.result); // Prints: hello
});
reader.readAsText(new Blob(['hello']));
```

---
Source: Node.js documentation, https://nodejs.org/api/globals.html. Licence: MIT.
