# Window: documentPictureInPicture property

The **`documentPictureInPicture`** read-only property of the
`Window` interface returns a reference to the `DocumentPictureInPicture` object for the current document context.

## Value

A `DocumentPictureInPicture` object instance.

## Examples

```js
const videoPlayer = document.getElementById("player");

// …

// Open a Picture-in-Picture window.
await window.documentPictureInPicture.requestWindow({
  width: videoPlayer.clientWidth,
  height: videoPlayer.clientHeight,
});

// …
```

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/API/Window/documentPictureInPicture. Licence: CC BY-SA 2.5, code examples CC0.
