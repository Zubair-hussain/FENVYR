# FileReader: FileReader() constructor

The **`FileReader()`** constructor creates a new `FileReader`.

For details about how to use `FileReader`, see [Using files from web applications](https://developer.mozilla.org/en-US/docs/Web/API/File_API/Using_files_from_web_applications).

## Syntax

```js
new FileReader()
```

### Parameters

None.

## Examples

The following code snippet shows creation of a `FileReader` object using the `FileReader()` constructor and subsequent usage of the object:

```js
function printFile(file) {
  const reader = new FileReader();
  reader.onload = (evt) => {
    console.log(evt.target.result);
  };
  reader.readAsText(file);
}
```

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/API/FileReader/FileReader. Licence: CC BY-SA 2.5, code examples CC0.
