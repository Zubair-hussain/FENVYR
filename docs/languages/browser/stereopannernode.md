# StereoPannerNode

The `StereoPannerNode` interface of the [Web Audio API](https://developer.mozilla.org/en-US/docs/Web/API/Web_Audio_API) represents a simple stereo panner node that can be used to pan an audio stream left or right. It is an `AudioNode` audio-processing module that positions an incoming audio stream in a stereo image using a low-cost equal-power [panning algorithm](https://webaudio.github.io/web-audio-api/#panning-algorithm).

The `pan` property takes a unitless value between `-1` (full left pan) and `1` (full right pan). This interface was introduced as a much simpler way to apply a simple panning effect than having to use a full `PannerNode`.

![The Stereo Panner Node moved the sound's position from the center of two speakers to the left.](stereopannernode.png)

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

- `StereoPannerNode()`
  - : Creates a new instance of a `StereoPannerNode` object.

## Instance properties

_Inherits properties from its parent, `AudioNode`_.

- `StereoPannerNode.pan` (read-only)
  - : An [a-rate](https://developer.mozilla.org/en-US/docs/Web/API/AudioParam#a-rate) `AudioParam` representing the amount of panning to apply.

## Instance methods

_No specific method; inherits methods from its parent, `AudioNode`_.

## Example

See [`BaseAudioContext.createStereoPanner()`](https://developer.mozilla.org/en-US/docs/Web/API/BaseAudioContext/createStereoPanner#examples) for example code.

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/API/StereoPannerNode. Licence: CC BY-SA 2.5, code examples CC0.
