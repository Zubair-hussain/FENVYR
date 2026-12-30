# Clipboard API: Interfaces

- `Clipboard`
  - : Provides an interface for reading and writing text and data to or from the system clipboard.
    The specification refers to this as the 'Async Clipboard API'.
- `ClipboardChangeEvent`
  - : Represents events fired whenever the contents of the system clipboard are changed.
- `ClipboardEvent`
  - : Represents events providing information related to modification of the clipboard, that is `cut`, `copy`, and `paste` events.
    The specification refers to this as the 'Clipboard Event API'.
- `ClipboardItem`
  - : Represents a single clipboard entry that can hold one or more media-type representations of the same data (such as versions in HTML and text).

### Extensions to other interfaces

The Clipboard API extends the following APIs, adding the listed features.

- `Navigator.clipboard` (read-only)
  - : Returns a `Clipboard` object that provides read and write access to the system clipboard.
- `Element` [`copy`](https://developer.mozilla.org/en-US/docs/Web/API/Element/copy_event) event
  - : An event fired whenever the user initiates a copy action.
- `Element` [`cut`](https://developer.mozilla.org/en-US/docs/Web/API/Element/cut_event) event
  - : An event fired whenever the user initiates a cut action.
- `Element` [`paste`](https://developer.mozilla.org/en-US/docs/Web/API/Element/paste_event) event
  - : An event fired whenever the user initiates a paste action.

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/API/Clipboard_API. Licence: CC BY-SA 2.5, code examples CC0.
