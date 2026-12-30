# DocumentPictureInPicture

The **`DocumentPictureInPicture`** interface of the `Document Picture-in-Picture API` is the entry point for creating and handling document picture-in-picture windows.

It is accessed via the `Window.documentPictureInPicture` property.

## Instance properties

_Inherits properties from its parent, `EventTarget`._

- `window` (read-only)
  - : Returns a `Window` instance representing the browsing context inside the Picture-in-Picture window.

## Instance methods

_Inherits methods from its parent, `EventTarget`._

- `requestWindow()`
  - : Opens the Picture-in-Picture window for the current main browsing context. Returns a `Promise` that fulfills with a `Window` instance representing the browsing context inside the Picture-in-Picture window.

## Events

_Inherits events from its parent, `EventTarget`._

- `enter`
  - : Fired when the Picture-in-Picture window is successfully opened.

## Examples

```js
const videoPlayer = document.getElementById("player");

// …

// Open a Picture-in-Picture window.
const pipWindow = await window.documentPictureInPicture.requestWindow({
  width: videoPlayer.clientWidth,
  height: videoPlayer.clientHeight,
});

// …
```

See [Document Picture-in-Picture API Example](https://mdn.github.io/dom-examples/document-picture-in-picture/) for a full working demo (see the full [source code](https://github.com/mdn/dom-examples/tree/main/document-picture-in-picture) also).

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/API/DocumentPictureInPicture. Licence: CC BY-SA 2.5, code examples CC0.
