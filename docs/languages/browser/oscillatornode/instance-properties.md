# OscillatorNode: Instance properties

_Also inherits properties from its parent, `AudioScheduledSourceNode`._

- `OscillatorNode.frequency` (read-only)
  - : An [a-rate](https://developer.mozilla.org/en-US/docs/Web/API/AudioParam#a-rate) `AudioParam` representing the frequency of oscillation in hertz (the value of the `AudioParam` can be changed). The default value is 440 Hz (a standard middle-A note).
- `OscillatorNode.detune` (read-only)
  - : An [a-rate](https://developer.mozilla.org/en-US/docs/Web/API/AudioParam#a-rate) `AudioParam` representing detuning of oscillation in cents (the value of the `AudioParam` can be changed). The default value is 0.
- `OscillatorNode.type`
  - : A string which specifies the shape of waveform to play; this can be one of a number of standard values, or `custom` to use a `PeriodicWave` to describe a custom waveform. Different waves will produce different tones. Standard values are `"sine"`, `"square"`, `"sawtooth"`, `"triangle"` and `"custom"`. The default is `"sine"`.

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/API/OscillatorNode. Licence: CC BY-SA 2.5, code examples CC0.
