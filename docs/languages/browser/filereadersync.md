# FileReaderSync

The **`FileReaderSync`** interface allows you to read `File` or `Blob` objects synchronously. This interface is [only available](https://developer.mozilla.org/en-US/docs/Web/API/Web_Workers_API/Functions_and_classes_available_to_workers) in [workers](https://developer.mozilla.org/en-US/docs/Web/API/Worker) as it enables synchronous I/O that could potentially block.

## Constructor

- `FileReaderSync()`
  - : Returns a new `FileReaderSync` object.

## Instance properties

This interface does not have any properties.

## Instance methods

- `FileReaderSync.readAsArrayBuffer()`
  - : This method converts a specified `Blob` or a `File` into an `ArrayBuffer` representing the input data as a binary string.
- `FileReaderSync.readAsBinaryString()` (deprecated)
  - : This method converts a specified `Blob` or a `File` into a string representing the input data as a binary string. This method is deprecated, consider using `readAsArrayBuffer()` instead.
- `FileReaderSync.readAsText()`
  - : This method converts a specified `Blob` or a `File` into a string representing the input data as a text string. The optional **`encoding`** parameter indicates the encoding to be used (e.g., iso-8859-1 or UTF-8). If not present, the method will apply a detection algorithm for it.
- `FileReaderSync.readAsDataURL()`
  - : This method converts a specified `Blob` or a `File` into a string representing the input data as a data URL.

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/API/FileReaderSync. Licence: CC BY-SA 2.5, code examples CC0.
