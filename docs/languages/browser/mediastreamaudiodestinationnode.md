# MediaStreamAudioDestinationNode

The `MediaStreamAudioDestinationNode` interface represents an audio destination consisting of a [WebRTC](https://developer.mozilla.org/en-US/docs/Web/API/WebRTC_API) `MediaStream` with a single `AudioMediaStreamTrack`, which can be used in a similar way to a `MediaStream` obtained from `navigator.mediaDevices.getUserMedia()`.

It is an `AudioNode` that acts as an audio destination, created using the `AudioContext.createMediaStreamDestination()` method.

<table class="properties">
  <tbody>
    <tr>
      <th scope="row">Number of inputs</th>
      <td><code>1</code></td>
    </tr>
    <tr>
      <th scope="row">Number of outputs</th>
      <td><code>0</code></td>
    </tr>
    <tr>
      <th scope="row">Channel count</th>
      <td><code>2</code></td>
    </tr>
    <tr>
      <th scope="row">Channel count mode</th>
      <td><code>"explicit"</code></td>
    </tr>
    <tr>
      <th scope="row">Channel count interpretation</th>
      <td><code>"speakers"</code></td>
    </tr>
  </tbody>
</table>

## Constructor

- `MediaStreamAudioDestinationNode()`
  - : Creates a new `MediaStreamAudioDestinationNode` object instance.

## Instance properties

_Inherits properties from its parent, `AudioNode`_.

- `MediaStreamAudioDestinationNode.stream` (read-only)
  - : A `MediaStream` containing a single `MediaStreamTrack` whose `kind` is `audio` and with the same number of channels as the node. You can use this property to get a stream out of the audio graph and feed it into another construct, such as a [Media Recorder](https://developer.mozilla.org/en-US/docs/Web/API/MediaStream_Recording_API).

## Instance methods

_Inherits methods from its parent, `AudioNode`_.

## Example

See [`AudioContext.createMediaStreamDestination()`](https://developer.mozilla.org/en-US/docs/Web/API/AudioContext/createMediaStreamDestination#examples) for example code that creates a `MediaStreamAudioDestinationNode` and uses it as a source for audio to be recorded.

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/API/MediaStreamAudioDestinationNode. Licence: CC BY-SA 2.5, code examples CC0.
