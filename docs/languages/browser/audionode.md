# AudioNode

The **`AudioNode`** interface is a generic interface for representing an audio processing module.

Examples include:

- an audio source (e.g., an HTML `<audio>` or `<video>` element, an `OscillatorNode`, etc.),
- the audio destination,
- intermediate processing module (e.g., a filter like `BiquadFilterNode` or `ConvolverNode`), or
- volume control (like `GainNode`)

> [!NOTE]
> An `AudioNode` can be target of events, therefore it implements the `EventTarget` interface.

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/API/AudioNode. Licence: CC BY-SA 2.5, code examples CC0.
