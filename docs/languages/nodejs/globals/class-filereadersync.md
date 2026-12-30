# Global objects: Class: FileReaderSync

> Stability: 1.1 - Active development. Enable this API with the
> [`--experimental-fileapi`][] CLI flag.

An implementation of {FileReaderSync} from the [File API][]. The File API
exposes it only in dedicated and shared workers. Node.js also exposes it on
the main thread and in [`node:worker_threads`][] when this flag is enabled.

`readAsArrayBuffer()`, `readAsBinaryString()`, `readAsText()`, and
`readAsDataURL()` read a {Blob} synchronously, including file-backed blobs
returned by [`fs.openAsBlob()`][]. If the underlying file has been removed,
the error is `NotFoundError`. If the file has changed since the blob was
created, the error is `NotReadableError`.

```js
const text = new FileReaderSync().readAsText(new Blob(['hello']));
console.log(text); // Prints: hello
```

---
Source: Node.js documentation, https://nodejs.org/api/globals.html. Licence: MIT.
