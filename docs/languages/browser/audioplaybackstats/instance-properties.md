# AudioPlaybackStats: Instance properties

- `AudioPlaybackStats.averageLatency` (read-only) (experimental)
  - : A number indicating the average latency since the audio context was initialized or since `AudioPlaybackStats.resetLatency()` was last called.
- `AudioPlaybackStats.minimumLatency` (read-only) (experimental)
  - : A number indicating the minimum latency since the audio context was initialized or since `AudioPlaybackStats.resetLatency()` was last called.
- `AudioPlaybackStats.maximumLatency` (read-only) (experimental)
  - : A number indicating the maximum latency since the audio context was initialized or since `AudioPlaybackStats.resetLatency()` was last called.
- `AudioPlaybackStats.totalDuration` (read-only) (experimental)
  - : A number indicating the total duration of all audio frames since the audio context was initialized.
- `AudioPlaybackStats.underrunDuration` (read-only) (experimental)
  - : A number indicating the total duration of the underrun events that have occurred since the audio context was initialized.
- `AudioPlaybackStats.underrunEvents` (read-only) (experimental)
  - : A number indicating how many underrun events have occurred since the audio context was initialized.

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/API/AudioPlaybackStats. Licence: CC BY-SA 2.5, code examples CC0.
