# HTMLMediaElement: Instance properties

_This interface also inherits properties from its ancestors `HTMLElement`, `Element`, `Node`, and `EventTarget`._

- `HTMLMediaElement.audioTracks` (read-only)
  - : An `AudioTrackList` that lists the `AudioTrack` objects contained in the element.
- `HTMLMediaElement.autoplay`
  - : A boolean value that reflects the [`autoplay`](https://developer.mozilla.org/en-US/docs/Web/HTML/Reference/Elements/video#autoplay) HTML attribute, indicating whether playback should automatically begin as soon as enough media is available to do so without interruption.

    > [!NOTE]
    > Automatically playing audio when the user doesn't expect or desire it is a poor user experience and should be avoided in most cases, though there are exceptions. See the [Autoplay guide for media and Web Audio APIs](https://developer.mozilla.org/en-US/docs/Web/Media/Guides/Autoplay) for more information. Keep in mind that browsers may ignore autoplay requests, so you should ensure that your code isn't dependent on autoplay working.

- `HTMLMediaElement.buffered` (read-only)
  - : Returns a `TimeRanges` object that indicates the ranges of the media source that the browser has buffered (if any) at the moment the `buffered` property is accessed.
- `HTMLMediaElement.controls`
  - : A boolean that reflects the [`controls`](https://developer.mozilla.org/en-US/docs/Web/HTML/Reference/Elements/video#controls) HTML attribute, indicating whether user interface items for controlling the resource should be displayed.
- `HTMLMediaElement.controlsList`
  - : Returns a `DOMTokenList` that helps the user agent select what controls to show on the media element whenever the user agent shows its own set of controls. The `DOMTokenList` takes one or more of three possible values: `nodownload`, `nofullscreen`, and `noremoteplayback`.
- `HTMLMediaElement.crossOrigin`
  - : A string indicating the [CORS setting](https://developer.mozilla.org/en-US/docs/Web/HTML/Reference/Attributes/crossorigin) for this media element.
- `HTMLMediaElement.currentSrc` (read-only)
  - : Returns a string with the absolute URL of the chosen media resource.
- `HTMLMediaElement.currentTime`
  - : A double-precision floating-point value indicating the current playback time in seconds; if the media has not started to play and has not been seeked, this value is the media's initial playback time. Setting this value seeks the media to the new time. The time is specified relative to the media's timeline.
- `HTMLMediaElement.defaultMuted`
  - : A boolean that reflects the [`muted`](https://developer.mozilla.org/en-US/docs/Web/HTML/Reference/Elements/video#muted) HTML attribute, which indicates whether the media element's audio output should be muted by default.
- `HTMLMediaElement.defaultPlaybackRate`
  - : A `double` indicating the default playback rate for the media.
- `HTMLMediaElement.disableRemotePlayback`
  - : A boolean that sets or returns the remote playback state, indicating whether the media element is allowed to have a remote playback UI.
- `HTMLMediaElement.duration` (read-only)
  - : A read-only double-precision floating-point value indicating the total duration of the media in seconds. If no media data is available, the returned value is `NaN`. If the media is of indefinite length (such as streamed live media, a WebRTC call's media, or similar), the value is `Infinity`.
- `HTMLMediaElement.ended` (read-only)
  - : Returns a boolean that indicates whether the media element has finished playing.
- `HTMLMediaElement.error` (read-only)
  - : Returns a `MediaError` object for the most recent error, or `null` if there has not been an error.
- `HTMLMediaElement.loading` (experimental)
  - : A string indicating whether the browser should load the media immediately (`eager`) or when it is needed (`lazy`). See [`<video loading>`](https://developer.mozilla.org/en-US/docs/Web/HTML/Reference/Elements/video#loading) and [`<audio loading>`](https://developer.mozilla.org/en-US/docs/Web/HTML/Reference/Elements/audio#loading) HTML attributes for more information.
- `HTMLMediaElement.loop`
  - : A boolean that reflects the [`loop`](https://developer.mozilla.org/en-US/docs/Web/HTML/Reference/Elements/video#loop) HTML attribute, which indicates whether the media element should start over when it reaches the end.
- `HTMLMediaElement.mediaKeys` (read-only)
  - : Returns a `MediaKeys` object, that is a set of keys that the element can use for decryption of media data during playback. If no key is available, it can be `null`.
- `HTMLMediaElement.muted`
  - : A boolean that determines whether audio is muted. `true` if the audio is muted and `false` otherwise.
- `HTMLMediaElement.networkState` (read-only)
  - : Returns a `unsigned short` (enumeration) indicating the current state of fetching the media over the network.
- `HTMLMediaElement.paused` (read-only)
  - : Returns a boolean that indicates whether the media element is paused.
- `HTMLMediaElement.playbackRate`
  - : A `double` that indicates the rate at which the media is being played back.
- `HTMLMediaElement.played` (read-only)
  - : Returns a `TimeRanges` object that contains the ranges of the media source that the browser has played, if any.
- `HTMLMediaElement.preload`
  - : A string that reflects the [`preload`](https://developer.mozilla.org/en-US/docs/Web/HTML/Reference/Elements/video#preload) HTML attribute, indicating what data should be preloaded, if any. Possible values are: `none`, `metadata`, `auto`.
- `HTMLMediaElement.preservesPitch`
  - : A boolean value that determines if the pitch of the sound will be preserved. If set to `false`, the pitch will adjust to the speed of the audio.
- `HTMLMediaElement.readyState` (read-only)
  - : Returns a `unsigned short` (enumeration) indicating the readiness state of the media.
- `HTMLMediaElement.remote` (read-only)
  - : Return a `RemotePlayback` object instance associated with the media element.
- `HTMLMediaElement.seekable` (read-only)
  - : Returns a `TimeRanges` object that contains the time ranges that the user is able to seek to, if any.
- `HTMLMediaElement.seeking` (read-only)
  - : Returns a boolean that indicates whether the media is in the process of seeking to a new position.
- `HTMLMediaElement.sinkId` (read-only)
  - : Returns a string that is the unique ID of the audio device delivering output, or an empty string if the user agent default audio device is being used.
- `HTMLMediaElement.src`
  - : A string that reflects the [`src`](https://developer.mozilla.org/en-US/docs/Web/HTML/Reference/Elements/video#src) HTML attribute, which contains the URL of a media resource to use.
- `HTMLMediaElement.srcObject`
  - : An object which serves as the source of the media associated with the `HTMLMediaElement`, or `null` if not assigned.
- `HTMLMediaElement.textTracks` (read-only)
  - : Returns a `TextTrackList` object containing the list of `TextTrack` objects contained in the element.
- `HTMLMediaElement.videoTracks` (read-only)
  - : Returns a `VideoTrackList` object containing the list of `VideoTrack` objects contained in the element.
- `HTMLMediaElement.volume`
  - : A `double` indicating the audio volume, from 0.0 (silent) to 1.0 (loudest).

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/API/HTMLMediaElement. Licence: CC BY-SA 2.5, code examples CC0.
