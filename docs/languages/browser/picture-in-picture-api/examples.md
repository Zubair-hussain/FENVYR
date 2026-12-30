# Picture-in-Picture API: Examples

### Toggling picture-in-picture mode

In this example, we have a `<video>` element in a web page, a `<button>` to toggle picture-in-picture, and an element to log information relevant for the example.
The `<button>` element is `disabled` initially until we've determined browser support.

```html
<video
  src="/shared-assets/videos/friday.mp4"
  id="video"
  muted
  controls
  loop
  width="300"></video>

<button id="pip-button" disabled>Toggle PiP</button>
<pre id="log"></pre>
```

```css
body {
  font:
    14px "Open Sans",
    sans-serif;
  padding: 0.5em;
}

button {
  display: block;
  margin-block: 1rem;
}
```

We first check if the browser supports PiP with `document.pictureInPictureEnabled`, and if it's not supported, we log that information to the `<pre>` element.
If it is available in the browser, we can enable the toggle to enter and exit PiP.

For the controls, an event listener on the `<button>` element calls a `togglePictureInPicture()` function that we've defined.
In `togglePictureInPicture()`, an `if` statement checks the value of the `document`'s `pictureInPictureElement` attribute.

- If the value is `null`, no video is in a floating window, so we can request the video to enter picture-in-picture mode.
  We do that by calling `HTMLVideoElement.requestPictureInPicture()` on the `<video>` element.
- If the value is not `null`, an element is currently in picture-in-picture mode.
  We can then call `document.exitPictureInPicture()` to bring the video back into its initial box, exiting picture-in-picture mode.

```js
const video = document.getElementById("video");
const pipButton = document.getElementById("pip-button");
const log = document.getElementById("log");

if (document.pictureInPictureEnabled) {
  pipButton.removeAttribute("disabled");
} else {
  log.innerText = "PiP not supported. Check browser compatibility for details.";
}

function togglePictureInPicture() {
  if (document.pictureInPictureElement) {
    document.exitPictureInPicture();
  } else {
    video.requestPictureInPicture();
  }
}

pipButton.addEventListener("click", togglePictureInPicture);
```

```css
:picture-in-picture {
  outline: 5px dashed green;
}
```

Clicking the "Toggle PiP" button lets the user toggle between playing the video in the page and in a floating window:

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/API/Picture-in-Picture_API. Licence: CC BY-SA 2.5, code examples CC0.
