# HTMLVideoElement

Implemented by the `<video>` element, the **`HTMLVideoElement`** interface provides special properties and methods for manipulating video objects. It also inherits properties and methods of `HTMLMediaElement` and `HTMLElement`.

The list of [supported media formats](https://developer.mozilla.org/en-US/docs/Web/Media/Guides/Formats) varies from one browser to the other. You should either provide your video in a single format that all the relevant browsers supports, or provide multiple video sources in enough different formats that all the browsers you need to support are covered.

## Instance properties

_Inherits properties from its parent interface, `HTMLMediaElement`, and `HTMLElement`._

- `HTMLVideoElement.disablePictureInPicture`
  - : Indicates if the user agent should suggest the picture-in-picture to users, or not.
- `HTMLVideoElement.height`
  - : A string that reflects the [`height`](https://developer.mozilla.org/en-US/docs/Web/HTML/Reference/Elements/video#height) HTML attribute, which specifies the height of the display area, in CSS pixels.
- `HTMLVideoElement.poster`
  - : A string that reflects the [`poster`](https://developer.mozilla.org/en-US/docs/Web/HTML/Reference/Elements/video#poster) HTML attribute, which specifies an image to show while no video data is available.
- `HTMLVideoElement.videoHeight` (read-only)
  - : Returns an unsigned integer value indicating the intrinsic height of the resource in CSS pixels, or 0 if no media is available yet.
- `HTMLVideoElement.videoWidth` (read-only)
  - : Returns an unsigned integer value indicating the intrinsic width of the resource in CSS pixels, or 0 if no media is available yet.
- `HTMLVideoElement.width`
  - : A string that reflects the [`width`](https://developer.mozilla.org/en-US/docs/Web/HTML/Reference/Elements/video#width) HTML attribute, which specifies the width of the display area, in CSS pixels.

### Firefox-specific properties

- `HTMLVideoElement.mozParsedFrames` (not standard) (read-only) (deprecated)
  - : Returns an `unsigned long` with the count of video frames that have been parsed from the media resource.
- `HTMLVideoElement.mozDecodedFrames` (not standard) (read-only) (deprecated)
  - : Returns an `unsigned long` with the count of parsed video frames that have been decoded into images.
- `HTMLVideoElement.mozPresentedFrames` (not standard) (read-only) (deprecated)
  - : Returns an `unsigned long` with the count of decoded frames that have been presented to the rendering pipeline for painting.
- `HTMLVideoElement.mozPaintedFrames` (not standard) (read-only) (deprecated)
  - : Returns an `unsigned long` with the count of presented frames which were painted on the screen.
- `HTMLVideoElement.mozFrameDelay` (not standard) (read-only) (deprecated)
  - : Returns a `double` with the time which the last painted video frame was late by, in seconds.
- `HTMLVideoElement.mozHasAudio` (not standard) (read-only) (deprecated)
  - : Returns a boolean indicating if there is some audio associated with the video.

## Instance methods

_Inherits methods from its parent interface, `HTMLMediaElement`, and `HTMLElement`._

- `HTMLVideoElement.cancelVideoFrameCallback()`
  - : Cancels a previously-registered video frame callback (see `requestVideoFrameCallback()`).
- `HTMLVideoElement.getVideoPlaybackQuality()`
  - : Returns a `VideoPlaybackQuality` object that contains the current playback metrics. This information includes things like the number of dropped or corrupted frames, as well as the total number of frames.
- `HTMLVideoElement.requestPictureInPicture()`
  - : Requests that the user agent enters the video into picture-in-picture mode.
- `HTMLVideoElement.requestVideoFrameCallback()`
  - : Registers a callback function that runs when a new video frame is sent to the compositor. This enables developers to perform efficient operations on each video frame.

## Events

_Inherits events from its parent interface, `HTMLMediaElement`, and `HTMLElement`._

Listen to these events using `addEventListener()` or by assigning an event listener to the `oneventname` property of this interface.

- `enterpictureinpicture`
  - : Fired when the `HTMLVideoElement` enters picture-in-picture mode successfully.
- `leavepictureinpicture`
  - : Fired when the `HTMLVideoElement` leaves picture-in-picture mode successfully.
- `resize`
  - : Fires when one or both of the `videoWidth` and `videoHeight` properties have just been updated.

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/API/HTMLVideoElement. Licence: CC BY-SA 2.5, code examples CC0.
