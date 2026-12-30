# HTMLMediaElement: Obsolete methods

_These methods are obsolete and should not be used, even if a browser still supports them._

- `HTMLMediaElement.mozCaptureStream()` (not standard)
  - : The Firefox-prefixed equivalent of `HTMLMediaElement.captureStream()`. See its [browser compatibility](https://developer.mozilla.org/en-US/docs/Web/API/HTMLMediaElement/captureStream#browser_compatibility) for details.
- `HTMLMediaElement.mozCaptureStreamUntilEnded()` (not standard) (deprecated)
  - : A non-standard, deprecated, method to capture the steam until it ended.
- `HTMLMediaElement.mozGetMetadata()` (not standard) (deprecated)
  - : Returns `Object`, which contains properties that represent metadata from the playing media resource as `{key: value}` pairs. A separate copy of the data is returned each time the method is called. This method must be called after the [`loadedmetadata`](https://developer.mozilla.org/en-US/docs/Web/API/HTMLMediaElement/loadedmetadata_event) event fires.

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/API/HTMLMediaElement. Licence: CC BY-SA 2.5, code examples CC0.
