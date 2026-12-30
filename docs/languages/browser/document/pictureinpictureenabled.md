# Document: pictureInPictureEnabled property

The **`pictureInPictureEnabled`** read-only property of the `Document` interface indicates whether or not picture-in-picture mode is available.

Picture-in-Picture mode is available by default unless denied by the page [Permissions-Policy](https://developer.mozilla.org/en-US/docs/Web/HTTP/Reference/Headers/Permissions-Policy/picture-in-picture).

## Value

A boolean value, which is `true` if a video can enter picture-in-picture and be displayed in a floating window by calling `HTMLVideoElement.requestPictureInPicture()`. If picture-in-picture mode isn't available, this value is `false`.

Although this property is read-only, it will not throw if it is modified (even in strict mode); the setter is a no-operation and will be ignored.

## Examples

### Basic usage

In this example, before attempting to enter picture-in-picture mode for a `<video>` element the value of `pictureInPictureEnabled` is checked, to avoid making the call if the feature is not available.

```js
function requestPictureInPicture() {
  if (document.pictureInPictureEnabled) {
    videoElement.requestPictureInPicture();
  } else {
    console.log("Your browser cannot use picture-in-picture right now");
  }
}
```

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/API/Document/pictureInPictureEnabled. Licence: CC BY-SA 2.5, code examples CC0.
