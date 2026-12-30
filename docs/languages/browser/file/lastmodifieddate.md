# File: lastModifiedDate property

> This is not standard.

The **`lastModifiedDate`** read-only property of the `File` interface returns the last modified date of the file. Files without a known last modified date return the current date.

## Value

A `Date` object indicating the date and time at which the file was last modified. The timestamp returned by `someFile.lastModifiedDate.getTime()` inherits the value and precision of `File.lastModified`, without introducing additional inaccuracy.

## Examples

```js
// fileInput is a HTMLInputElement: <input type="file" multiple id="my-file-input">
const fileInput = document.getElementById("my-file-input");

for (const file of fileInput.files) {
  console.log(
    `${file.name} has a last modified date of ${file.lastModifiedDate}`,
  );
}
```

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/API/File/lastModifiedDate. Licence: CC BY-SA 2.5, code examples CC0.
