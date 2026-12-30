# WaveShaperNode

The **`WaveShaperNode`** interface represents a non-linear distorter.

It is an `AudioNode` that uses a curve to apply a wave shaping distortion to the signal. Beside obvious distortion effects, it is often used to add a warm feeling to the signal.

A `WaveShaperNode` always has exactly one input and one output.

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
      <td><code>"max"</code></td>
    </tr>
    <tr>
      <th scope="row">Channel count</th>
      <td><code>2</code> (not used in the default count mode)</td>
    </tr>
    <tr>
      <th scope="row">Channel interpretation</th>
      <td><code>"speakers"</code></td>
    </tr>
  </tbody>
</table>

## Constructor

- `WaveShaperNode()`
  - : Creates a new instance of a `WaveShaperNode` object.

## Instance properties

_Inherits properties from its parent, `AudioNode`_.

- `WaveShaperNode.curve`
  - : A `Float32Array` of numbers describing the distortion to apply.
- `WaveShaperNode.oversample`
  - : An enumerated value indicating if oversampling must be used. Oversampling is a technique for creating more samples (up-sampling) before applying the distortion effect to the audio signal.

## Instance methods

_No specific method; inherits methods from its parent, `AudioNode`_.

## Example

See [`BaseAudioContext.createWaveShaper()`](https://developer.mozilla.org/en-US/docs/Web/API/BaseAudioContext/createWaveShaper#examples) for example code.

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/API/WaveShaperNode. Licence: CC BY-SA 2.5, code examples CC0.
