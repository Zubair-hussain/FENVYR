# URL: createObjectURL() static method

The **`createObjectURL()`** static method of the `URL` interface
creates a string containing a [blob URL](https://developer.mozilla.org/en-US/docs/Web/URI/Reference/Schemes/blob) pointing to the object given in the parameter.

For more information, see [blob URLs](https://developer.mozilla.org/en-US/docs/Web/URI/Reference/Schemes/blob).

To release an object URL, call `revokeObjectURL()`.

> [!NOTE]
> This feature is _not_ available in [Service Workers](https://developer.mozilla.org/en-US/docs/Web/API/Service_Worker_API) due to its
> potential to create memory leaks.

## Syntax

```js
URL.createObjectURL(object)
```

### Parameters

- `object`
  - : A `Blob` (such as a `File`) or `MediaSource` object to
    create an object URL for.

### Return value

A string containing an object URL that can be used to reference the
contents of the specified source `object`.

## Examples

See [Using object URLs to display images](https://developer.mozilla.org/en-US/docs/Web/API/File_API/Using_files_from_web_applications#example_using_object_urls_to_display_images).

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/API/URL/createObjectURL_static. Licence: CC BY-SA 2.5, code examples CC0.
