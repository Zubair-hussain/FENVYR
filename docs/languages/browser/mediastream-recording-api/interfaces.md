# MediaStream Recording API: Interfaces

- `BlobEvent`
  - : Each time a chunk of media data is finished being recorded, it's delivered to consumers in `Blob` form using a `BlobEvent` of type `dataavailable`.
- `MediaRecorder`
  - : The primary interface that implements the MediaStream Recording API.
- `MediaRecorderErrorEvent` (deprecated) (not standard)
  - : The interface that represents errors thrown by the MediaStream Recording API. Its `error` property is a `DOMException` that specifies that error occurred.

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/API/MediaStream_Recording_API. Licence: CC BY-SA 2.5, code examples CC0.
