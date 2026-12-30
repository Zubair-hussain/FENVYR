# MediaStreamTrackAudioSourceNode

The **`MediaStreamTrackAudioSourceNode`** interface is a type of `AudioNode` which represents a source of audio data taken from a specific `MediaStreamTrack` obtained through the [WebRTC](https://developer.mozilla.org/en-US/docs/Web/API/WebRTC_API) or [Media Capture and Streams](https://developer.mozilla.org/en-US/docs/Web/API/Media_Capture_and_Streams_API) APIs.

The audio itself might be input from a microphone or other audio sampling device, or might be received through a `RTCPeerConnection`, among other possible options.

A `MediaStreamTrackAudioSourceNode` has no inputs and exactly one output, and is created using the `AudioContext.createMediaStreamTrackSource()` method. This interface is similar to `MediaStreamAudioSourceNode`, except it lets you specifically state the track to use, rather than assuming the first audio track on a stream.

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
        defined by the first audio `MediaStreamTrack`
        passed to the
        `AudioContext.createMediaStreamTrackSource()`
        method that created it.
      </td>
    </tr>
  </tbody>
</table>

## Constructor

- `MediaStreamTrackAudioSourceNode()`
  - : Creates a new `MediaStreamTrackAudioSourceNode` object instance with the specified options.

## Instance properties

_The `MediaStreamTrackAudioSourceNode` interface has no properties of its own; however, it inherits the properties of its parent, `AudioNode`._

## Instance methods

_Inherits methods from its parent, `AudioNode`_.

## Example

See [`AudioContext.createMediaStreamSource()`](https://developer.mozilla.org/en-US/docs/Web/API/AudioContext/createMediaStreamSource#examples) for example code that uses this object.

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/API/MediaStreamTrackAudioSourceNode. Licence: CC BY-SA 2.5, code examples CC0.
