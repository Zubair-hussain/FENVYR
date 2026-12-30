# PictureInPictureWindow

The **`PictureInPictureWindow`** interface represents an object able to programmatically obtain the **`width`** and **`height`** and **`resize event`** of the floating video window.

An object with this interface is obtained using the `HTMLVideoElement.requestPictureInPicture()` promise return value.

## Instance properties

_The `PictureInPictureWindow` interface doesn't inherit any properties._

- `PictureInPictureWindow.width` (read-only)
  - : Determines the width of the floating video window.
- `PictureInPictureWindow.height` (read-only)
  - : Determines the height of the floating video window.

## Instance methods

_The `PictureInPictureWindow` interface doesn't inherit any methods._

## Events

_The `PictureInPictureWindow` interface doesn't inherit any events._

- `resize`
  - : Sent to a `PictureInPictureWindow` when the floating video window is resized.

## Examples

Given a `<button>` and a `<video>`, clicking the button will make the video enter the picture-in-picture mode; we then attach an event to print the floating video window dimensions to the console.

```js
const button = document.querySelector("button");
const video = document.querySelector("video");

function printPipWindowDimensions(evt) {
  const pipWindow = evt.target;
  console.log(
    `The floating window dimensions are: ${pipWindow.width}x${pipWindow.height}px`,
  );
  // will print:
  // The floating window dimensions are: 640x360px
}

button.onclick = () => {
  video.requestPictureInPicture().then((pictureInPictureWindow) => {
    pictureInPictureWindow.onresize = printPipWindowDimensions;
  });
};
```

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/API/PictureInPictureWindow. Licence: CC BY-SA 2.5, code examples CC0.
