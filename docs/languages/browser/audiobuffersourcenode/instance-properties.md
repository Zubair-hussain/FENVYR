# AudioBufferSourceNode: Instance properties

_Inherits properties from its parent, `AudioScheduledSourceNode`_.

- `AudioBufferSourceNode.buffer`
  - : An `AudioBuffer` that defines the audio asset to be played, or when set to the value `null`, defines a single channel of silence (in which every sample is 0.0).
- `AudioBufferSourceNode.detune` (read-only)
  - : A [k-rate](https://developer.mozilla.org/en-US/docs/Web/API/AudioParam#k-rate) `AudioParam` representing detuning of playback in [cents](https://en.wikipedia.org/wiki/Cent_%28music%29). This value is compounded with `playbackRate` to determine the speed at which the sound is played. Its default value is `0` (meaning no detuning), and its nominal range is -∞ to ∞.
- `AudioBufferSourceNode.loop`
  - : A Boolean attribute indicating if the audio asset must be replayed when the end of the `AudioBuffer` is reached. Its default value is `false`.
- `AudioBufferSourceNode.loopStart` (optional)
  - : A floating-point value indicating the time, in seconds, at which playback of the `AudioBuffer` must begin when `loop` is `true`. Its default value is `0` (meaning that at the beginning of each loop, playback begins at the start of the audio buffer).
- `AudioBufferSourceNode.loopEnd` (optional)
  - : A floating-point number indicating the time, in seconds, at which playback of the `AudioBuffer` stops and loops back to the time indicated by `loopStart`, if `loop` is `true`. The default value is `0`.
- `AudioBufferSourceNode.playbackRate` (read-only)
  - : A [k-rate](https://developer.mozilla.org/en-US/docs/Web/API/AudioParam#k-rate) `AudioParam` that defines the speed factor at which the audio asset will be played, where a value of 1.0 is the sound's natural sampling rate. Since no pitch correction is applied on the output, this can be used to change the pitch of the sample. This value is compounded with `detune` to determine the final playback rate.

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/API/AudioBufferSourceNode. Licence: CC BY-SA 2.5, code examples CC0.
