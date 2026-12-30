# MediaElementAudioSourceNode

The `MediaElementAudioSourceNode` interface represents an audio source consisting of an HTML `<audio>` or `<video>` element. It is an `AudioNode` that acts as an audio source.

A `MediaElementAudioSourceNode` has no inputs and exactly one output, and is created using the `AudioContext.createMediaElementSource()` method. The number of channels in the output equals the number of channels of the audio referenced by the `HTMLMediaElement` used in the creation of the node, or is 1 if the `HTMLMediaElement` has no audio.

<table class="properties">
  <tbody>
    <tr>
      <th scope="row">Number of inputs</th>
      <td><code>0</code></td>
    </tr>
    <tr>
      <th scope="row">Number of outputs</th>
      <td><code>1</code></td>
    </tr>
    <tr>
      <th scope="row">Channel count</th>
      <td>
        2 (but note that `AudioNode.channelCount` is only used for up-mixing and down-mixing `AudioNode` inputs, and <code>MediaElementAudioSourceNode</code> doesn't have any input)
      </td>
    </tr>
  </tbody>
</table>

## Constructor

- `MediaElementAudioSourceNode()`
  - : Creates a new `MediaElementAudioSourceNode` object instance.

## Instance properties

_Inherits properties from its parent, `AudioNode`_.

- `mediaElement` (read-only)
  - : The `HTMLMediaElement` used when constructing this `MediaStreamAudioSourceNode`.

## Instance methods

_Inherits methods from its parent, `AudioNode`_.

## Example

See [`AudioContext.createMediaElementSource()`](https://developer.mozilla.org/en-US/docs/Web/API/AudioContext/createMediaElementSource#examples) for example code.

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/API/MediaElementAudioSourceNode. Licence: CC BY-SA 2.5, code examples CC0.
