# JavaScript typed arrays: Web APIs using typed arrays

These are some examples of APIs that make use of typed arrays; there are others, and more are being added all the time.

- [`FileReader.prototype.readAsArrayBuffer()`](https://developer.mozilla.org/en-US/docs/Web/API/FileReader/readAsArrayBuffer)
  - : The `FileReader.prototype.readAsArrayBuffer()` method starts reading the contents of the specified [`Blob`](https://developer.mozilla.org/en-US/docs/Web/API/Blob) or [`File`](https://developer.mozilla.org/en-US/docs/Web/API/File).
- [`fetch()`](https://developer.mozilla.org/en-US/docs/Web/API/Window/fetch)
  - : The [`body`](https://developer.mozilla.org/en-US/docs/Web/API/RequestInit#body) option to `fetch()` can be a typed array or `ArrayBuffer`, enabling you to send these objects as the payload of a `POST` request.
- [`ImageData.data`](https://developer.mozilla.org/en-US/docs/Web/API/ImageData)
  - : Is a `Uint8ClampedArray` representing a one-dimensional array containing the data in the RGBA order, with integer values between `0` and `255` inclusive.

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/JavaScript/Guide/Typed_arrays. Licence: CC BY-SA 2.5, code examples CC0.
