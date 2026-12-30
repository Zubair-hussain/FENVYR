# Screen Capture API: Additions to existing dictionaries

The Screen Capture API adds properties to the following dictionaries defined by other specifications.

### MediaTrackConstraints

- `MediaTrackConstraints.displaySurface`
  - : A [`ConstrainDOMString`](https://developer.mozilla.org/en-US/docs/Web/API/MediaTrackConstraints#constraindomstring) indicating what type of display surface is to be captured. The value is one of `browser`, `monitor`, or `window`.
- `MediaTrackConstraints.logicalSurface`
  - : Indicates whether or not the video in the stream represents a logical display surface (that is, one which may not be entirely visible onscreen, or may be completely offscreen). A value of `true` indicates a logical display surface is to be captured.
- `MediaTrackConstraints.suppressLocalAudioPlayback`
  - : Controls whether the audio playing in a tab will continue to be played out of a user's local speakers when the tab is captured, or whether it will be suppressed. A value of `true` indicates that it will be suppressed.

### MediaStreamTrack.getSettings()

There are additional properties in the object returned by `MediaStreamTrack.getSettings()`.

- [`cursor`](https://developer.mozilla.org/en-US/docs/Web/API/MediaStreamTrack/getSettings#cursor)
  - : A string which indicates whether or not the display surface currently being captured includes the mouse cursor, and if so, whether it's only visible while the mouse is in motion or if it's always visible. The value is one of `always`, `motion`, or `never`.
- [`displaySurface`](https://developer.mozilla.org/en-US/docs/Web/API/MediaStreamTrack/getSettings#displaysurface)
  - : A string indicating what type of display surface is currently being captured. The value is one of `browser`, `monitor`, or `window`.
- [`logicalSurface`](https://developer.mozilla.org/en-US/docs/Web/API/MediaStreamTrack/getSettings#logicalsurface)
  - : A boolean value, which is `true` if the video being captured doesn't directly correspond to a single onscreen display area.
- [`suppressLocalAudioPlayback`](https://developer.mozilla.org/en-US/docs/Web/API/MediaStreamTrack/getSettings#suppresslocalaudioplayback)
  - : A boolean value, which is `true` if the audio being captured is not played out of the user's local speakers.
- [`screenPixelRatio`](https://developer.mozilla.org/en-US/docs/Web/API/MediaStreamTrack/getSettings#screenpixelratio)
  - : A number representing the ratio of the physical size of a pixel on the captured display surface (displayed at its physical resolution) to the logical size of a CSS pixel on the capturing screen (displayed at its logical resolution). It cannot be used as a constraint or capability.

### MediaDevices.getSupportedConstraints()

There are three additional properties in the object returned by `MediaDevices.getSupportedConstraints()`.

- `displaySurface`
  - : A boolean, which is `true` if the current environment supports the `MediaTrackConstraints.displaySurface` constraint.
- `logicalSurface`
  - : A boolean, which is `true` if the current environment supports the constraint `MediaTrackConstraints.logicalSurface`.
- `suppressLocalAudioPlayback`
  - : A boolean, which is `true` if the current environment supports the constraint `MediaTrackConstraints.suppressLocalAudioPlayback`.

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/API/Screen_Capture_API. Licence: CC BY-SA 2.5, code examples CC0.
