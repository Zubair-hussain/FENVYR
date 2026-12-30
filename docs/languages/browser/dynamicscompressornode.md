# DynamicsCompressorNode

The `DynamicsCompressorNode` interface provides a compression effect, which lowers the volume of the loudest parts of a signal.
Compression can help prevent clipping and distortion when multiple sounds are combined, and it is also used in music production and game audio for dynamic control, tone shaping, and creative effects.
`DynamicsCompressorNode` is an `AudioNode` that has exactly one input and one output.

<table class="properties">
  <tbody>
    <tr>
      <th scope="row">Number of inputs</th>
      <td><code>1</code></td>
    </tr>
    <tr>
      <th scope="row">Number of outputs</th>
      <td><code>1</code></td>
    </tr>
    <tr>
      <th scope="row">Channel count mode</th>
      <td><code>"clamped-max"</code></td>
    </tr>
    <tr>
      <th scope="row">Channel count</th>
      <td><code>2</code></td>
    </tr>
    <tr>
      <th scope="row">Channel interpretation</th>
      <td><code>"speakers"</code></td>
    </tr>
  </tbody>
</table>

## Constructor

- `DynamicsCompressorNode()`
  - : Creates a new instance of a `DynamicsCompressorNode` object.

## Instance properties

_Inherits properties from its parent, `AudioNode`_.

- `DynamicsCompressorNode.threshold` (read-only)
  - : A [k-rate](https://developer.mozilla.org/en-US/docs/Web/API/AudioParam#k-rate) `AudioParam` representing the decibel value above which the compression will start taking effect.
- `DynamicsCompressorNode.knee` (read-only)
  - : A [k-rate](https://developer.mozilla.org/en-US/docs/Web/API/AudioParam#k-rate) `AudioParam` containing a decibel value representing the range above the threshold where the curve smoothly transitions to the compressed portion.
- `DynamicsCompressorNode.ratio` (read-only)
  - : A [k-rate](https://developer.mozilla.org/en-US/docs/Web/API/AudioParam#k-rate) `AudioParam` representing the amount of change, in dB, needed in the input for a 1 dB change in the output.
- `DynamicsCompressorNode.reduction` (read-only)
  - : A `float` representing the amount of gain reduction currently applied by the compressor to the signal.
- `DynamicsCompressorNode.attack` (read-only)
  - : A [k-rate](https://developer.mozilla.org/en-US/docs/Web/API/AudioParam#k-rate) `AudioParam` representing the amount of time, in seconds, required to reduce the gain by 10 dB.
- `DynamicsCompressorNode.release` (read-only)
  - : A [k-rate](https://developer.mozilla.org/en-US/docs/Web/API/AudioParam#k-rate) `AudioParam` representing the amount of time, in seconds, required to increase the gain by 10 dB.

## Instance methods

_No specific methods; inherits methods from its parent, `AudioNode`_.

## Example

See [`BaseAudioContext.createDynamicsCompressor()`](https://developer.mozilla.org/en-US/docs/Web/API/BaseAudioContext/createDynamicsCompressor#examples) example code.

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/API/DynamicsCompressorNode. Licence: CC BY-SA 2.5, code examples CC0.
