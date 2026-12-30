# HTMLMediaElement: Instance methods

_This interface also inherits methods from its ancestors `HTMLElement`, `Element`, `Node`, and `EventTarget`._

- `HTMLMediaElement.addTextTrack()`
  - : Adds a new `TextTrack` object (such as a track for subtitles) to a media element. This is a programmatic interface only and does not affect the DOM.
- `HTMLMediaElement.captureStream()`
  - : Returns `MediaStream`, captures a stream of the media content.
- `HTMLMediaElement.canPlayType()`
  - : Given a string specifying a MIME media type (potentially with the [`codecs` parameter](https://developer.mozilla.org/en-US/docs/Web/Media/Guides/Formats/codecs_parameter) included), `canPlayType()` returns the string `probably` if the media should be playable, `maybe` if there's not enough information to determine whether the media will play or not, or an empty string if the media cannot be played.
- `HTMLMediaElement.fastSeek()`
  - : Quickly seeks to the given time with low precision.
- `HTMLMediaElement.getStartDate()`
  - : Returns a `Date` object representing the real-world date and time corresponding to the beginning of the media. For live streams, this is the time the broadcast began on the server, which may be before the user started watching.
- `HTMLMediaElement.load()`
  - : Resets the media to the beginning and selects the best available source from the sources provided using the [`src`](https://developer.mozilla.org/en-US/docs/Web/HTML/Reference/Elements/video#src) attribute or the `<source>` element.
- `HTMLMediaElement.pause()`
  - : Pauses the media playback.
- `HTMLMediaElement.play()`
  - : Begins playback of the media.
- `HTMLMediaElement.setMediaKeys()`
  - : Returns `Promise`. Sets the `MediaKeys` keys to use when decrypting media during playback.
- `HTMLMediaElement.setSinkId()`
  - : Sets the ID of the audio device to use for output and returns a `Promise`. This only works when the application is authorized to use the specified device.

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/API/HTMLMediaElement. Licence: CC BY-SA 2.5, code examples CC0.
