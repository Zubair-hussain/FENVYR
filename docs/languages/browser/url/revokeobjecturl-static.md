# URL: revokeObjectURL() static method

The **`revokeObjectURL()`** static method of the `URL` interface
releases an existing object URL which was previously created by calling
`URL.createObjectURL()`.

For more information, see [blob URLs](https://developer.mozilla.org/en-US/docs/Web/URI/Reference/Schemes/blob).

Call this method when you've finished
using an object URL to let the browser know not to keep the reference to the file any
longer.

If the `objectURL` argument passed is not a currently-active object URL — for example if it is an invalid URL, non-object URL, or is already revoked — then calling this method does nothing.

> [!NOTE]
> This method is _not_ available in [Service Workers](https://developer.mozilla.org/en-US/docs/Web/API/Service_Worker_API), due to
> issues with the `Blob` interface's life cycle and the potential for leaks.

## Syntax

```js
URL.revokeObjectURL(objectURL)
```

### Parameters

- `objectURL`
  - : A string representing an object URL that was previously created by
    calling `createObjectURL()`.

### Return value

None (`undefined`).

## Examples

See [Using object URLs to display images](https://developer.mozilla.org/en-US/docs/Web/API/File_API/Using_files_from_web_applications#example_using_object_urls_to_display_images).

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/API/URL/revokeObjectURL_static. Licence: CC BY-SA 2.5, code examples CC0.
