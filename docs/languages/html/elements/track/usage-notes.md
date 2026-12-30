# `<track>` HTML embed text track element: Usage notes

### Track data types

The type of data that `track` adds to the media is set in the `kind` attribute, which can take values of `subtitles`, `captions`, `chapters` or `metadata`. The element points to a source file containing timed text that the browser exposes when the user requests additional data.

A media element cannot have more than one `track` with the same `kind`, `srclang`, and `label`.

### Detecting cue changes

The underlying `TextTrack`, indicated by the `track` property, receives a `cuechange` event every time the currently-presented cue is changed. This happens even if the track isn't associated with a media element.

If the track _is_ associated with a media element, using the `<track>` element as a child of the `<audio>` or `<video>` element, the `cuechange` event is also sent to the `HTMLTrackElement`.

```js
let textTrackElem = document.getElementById("text-track");

textTrackElem.addEventListener("cuechange", (event) => {
  let cues = event.target.track.activeCues;
});
```

### Adding text tracks programmatically

The JavaScript interface that represents the `<track>` element is `HTMLTrackElement`.
The text track associated with an element can be obtained from the `HTMLTrackElement.track` property, and is of type `TextTrack`.

`TextTrack` objects also can be added to a `HTMLVideoElement` or `HTMLAudioElement` elements using the `HTMLMediaElement.addTextTrack()` method.
The `TextTrack` objects associated with a media element stored in a `TextTrackList`, which can be retrieved using the `HTMLMediaElement.textTracks` property.

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/HTML/Reference/Elements/track. Licence: CC BY-SA 2.5, code examples CC0.
