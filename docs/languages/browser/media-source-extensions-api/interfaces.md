# Media Source API: Interfaces

- `MediaSource`
  - : Represents a media source to be played via an `HTMLMediaElement` object.
- `MediaSourceHandle`
  - : A proxy for a `MediaSource` that can be transferred from a dedicated worker back to the main thread and attached to a media element via its `HTMLMediaElement.srcObject` property.
- `SourceBuffer`
  - : Represents a chunk of media to be passed into an `HTMLMediaElement` via a `MediaSource` object.
- `SourceBufferList`
  - : A simple container list for multiple `SourceBuffer` objects.
- `ManagedMediaSource`
  - : A `MediaSource` that actively manages its memory content. Unlike a regular `MediaSource`, a `ManagedMediaSource` can evict content from its source buffers at any time for reasons such as memory or hardware limitations.
- `ManagedSourceBuffer`
  - : A `SourceBuffer` created by a `ManagedMediaSource`. Fires `bufferedchange` events to notify the application when buffered ranges are modified, including when the user agent evicts content.
- `BufferedChangeEvent`
  - : The event object for the `bufferedchange` event, which contains `TimeRanges` representing the added and removed buffered ranges.
- `VideoPlaybackQuality`
  - : Contains information about the quality of video being played by a `<video>` element, such as number of dropped or corrupted frames. Returned by the `HTMLVideoElement.getVideoPlaybackQuality()` method.

### Extensions to other interfaces

- `HTMLMediaElement.buffered`
  - : Returns a `TimeRanges` object that indicates the ranges of the media source that the browser has buffered (if any) at the moment the `buffered` property is accessed.
- `HTMLMediaElement.seekable`
  - : Returns a `TimeRanges` object that contains the time ranges that the user is able to seek to, if any.
- `HTMLMediaElement.srcObject`
  - : A media provider object representing the media resource to play or that has played in the current `HTMLMediaElement`, or `null` if not assigned.
- `HTMLVideoElement.getVideoPlaybackQuality()`
  - : Returns a `VideoPlaybackQuality` object for the currently played video.
- `AudioTrack.sourceBuffer`, `VideoTrack.sourceBuffer`, `TextTrack.sourceBuffer`
  - : Returns the `SourceBuffer` that created the track in question.

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/API/Media_Source_Extensions_API. Licence: CC BY-SA 2.5, code examples CC0.
