# HTMLMediaElement: Obsolete properties

These properties are obsolete and should not be used, even if a browser still supports them.

- `HTMLMediaElement.controller` (deprecated) (not standard)
  - : A `MediaController` object that represents the media controller assigned to the element, or `null` if none is assigned.
- `HTMLMediaElement.mediaGroup` (deprecated) (not standard)
  - : A string that reflects the `mediagroup` HTML attribute, which indicates the name of the group of elements it belongs to. A group of media elements shares a common `MediaController`.
- `HTMLMediaElement.mozAudioCaptured` (read-only) (not standard) (deprecated)
  - : Returns a boolean. Related to audio stream capture.
- `HTMLMediaElement.mozFragmentEnd` (read-only) (not standard) (deprecated)
  - : A `double` that provides access to the fragment end time if the media element has a fragment URI for `currentSrc`, otherwise it is equal to the media duration.

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/API/HTMLMediaElement. Licence: CC BY-SA 2.5, code examples CC0.
