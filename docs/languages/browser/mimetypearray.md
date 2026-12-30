# MimeTypeArray

The **`MimeTypeArray`** interface returns an array of `MimeType` instances, each of which contains information about a supported browser plugins. This object is returned by the deprecated `Navigator.mimeTypes` property.

This interface was an [attempt to create an unmodifiable list](https://stackoverflow.com/questions/74630989/why-use-domstringlist-rather-than-an-array/74641156#74641156) and only continues to be supported to not break code that's already using it. Modern APIs represent list structures using types based on JavaScript [arrays](https://developer.mozilla.org/en-US/docs/Web/JavaScript/Reference/Global_Objects/Array), thus making many array methods available, and at the same time imposing additional semantics on their usage (such as making their items read-only).

## Instance properties

- `MimeTypeArray.length` (read-only) (deprecated)
  - : The number of items in the array.

## Instance methods

- `MimeTypeArray.item()` (deprecated)
  - : Returns the `MimeType` object with the specified index.
- `MimeTypeArray.namedItem()` (deprecated)
  - : Returns the `MimeType` object with the specified name.

## Example

The following example tests whether a plugin is available for the 'application/pdf' mime type and if so, logs its description.

```js
const mimeTypes = navigator.mimeTypes;
const pdf = mimeTypes.namedItem("application/pdf");

if (pdf) {
  console.log(pdf.description);
}
```

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/API/MimeTypeArray. Licence: CC BY-SA 2.5, code examples CC0.
