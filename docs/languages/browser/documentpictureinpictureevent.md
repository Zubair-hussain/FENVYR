# DocumentPictureInPictureEvent

The **`DocumentPictureInPictureEvent`** interface of the `Document Picture-in-Picture API` is the event object for the `enter` event, which fires when the Picture-in-Picture window is opened.

## Constructor

- `DocumentPictureInPictureEvent()`
  - : Creates a new `DocumentPictureInPictureEvent` object instance.

## Instance properties

_Inherits properties from its parent, `Event`._

- `window` (read-only)
  - : Returns a `Window` instance representing the browsing context inside the `DocumentPictureInPicture` window the event was fired on.

## Instance methods

_Inherits methods from its parent, `Event`._

## Examples

```js
documentPictureInPicture.addEventListener("enter", (event) => {
  const pipWindow = event.window;
  console.log("Video player has entered the pip window");

  const pipMuteButton = pipWindow.document.createElement("button");
  pipMuteButton.textContent = "Mute";
  pipMuteButton.addEventListener("click", () => {
    const pipVideo = pipWindow.document.querySelector("#video");
    if (!pipVideo.muted) {
      pipVideo.muted = true;
      pipMuteButton.textContent = "Unmute";
    } else {
      pipVideo.muted = false;
      pipMuteButton.textContent = "Mute";
    }
  });

  pipWindow.document.body.append(pipMuteButton);
});
```

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/API/DocumentPictureInPictureEvent. Licence: CC BY-SA 2.5, code examples CC0.
