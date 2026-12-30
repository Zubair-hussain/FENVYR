# AudioPlaybackStats

> This is experimental.

The **`AudioPlaybackStats`** interface of the [Web Audio API](https://developer.mozilla.org/en-US/docs/Web/API/Web_Audio_API) provides access to duration, underrun, and latency statistics for the associated `AudioContext`. These statistics allow you to measure audio delay and glitches.

An audio context's `AudioPlaybackStats` object can be accessed via its `AudioContext.playbackStats` property. The returned `AudioPlaybackStats` object is live — the contained property values are updated once every second.

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/API/AudioPlaybackStats. Licence: CC BY-SA 2.5, code examples CC0.
