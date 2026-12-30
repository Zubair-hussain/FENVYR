# Window: requestFileSystem() method

> This is not standard.

The non-standard `Window` method
**`requestFileSystem()`** method is a Google Chrome-specific
method which lets a website or app gain access to a sandboxed file system for its own
use. The returned `FileSystem` is then available for use with the other [file system APIs](https://developer.mozilla.org/en-US/docs/Web/API/File_and_Directory_Entries_API).

> [!NOTE]
> This method is prefixed with `webkit` in all browsers that implement it.

## Syntax

```js
requestFileSystem(type, size, successCallback)
requestFileSystem(type, size, successCallback, errorCallback)
```

### Parameters

- `type`
  - : The type of storage to request. Specify `Window.TEMPORARY` if it's
    acceptable for the browser to delete the files at its own discretion, such as if
    storage space runs low, or `Window.PERSISTENT` if you need the files to
    remain in place unless the user or the website or app explicitly permit it.
    Persistent storage requires that the user grant the site quota.
- `size`
  - : The amount of storage space you wish to have allocated for your app's use.
- `successCallback`
  - : A function which is invoked when the file system has been successfully obtained. The
    callback receives a single parameter: a `FileSystem` object representing
    the file system the app has permission to use.
- `errorCallback` (optional)
  - : An optional parameter specifying a function which is called if an error occurs while
    attempting to obtain the file system, or if the user denies permission to create or
    access the file system. The callback receives as input a single parameter: a
    `DOMException` object describing the error.

### Return value

None (`undefined`).

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/API/Window/requestFileSystem. Licence: CC BY-SA 2.5, code examples CC0.
