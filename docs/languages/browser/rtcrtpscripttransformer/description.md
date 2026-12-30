# RTCRtpScriptTransformer: Description

A `RTCRtpScriptTransformer` instance is created as part of construction of an associated `RTCRtpScriptTransform`, which specifies the worker in which the transformer is created and options that will be passed to it.

The transformer is made available to a worker through the `rtctransform` event `transformer` property.
This event is fired on construction of the associated `RTCRtpScriptTransform` and when an encoded frame is enqueued on the `RTCRtpScriptTransformer.readable` from a codec (outgoing) or from the packetizer (incoming).

The transformer exposes a `readable` and `writable` stream into the worker, along with an `options` object provided to the `RTCRtpScriptTransform` on construction.
When the associated `RTCRtpScriptTransform` is assigned to a `RTCRtpSender` or `RTCRtpReceiver`, encoded media frames from the WebRTC sender or receiver pipelines are enqueued on the `readable` stream.

A WebRTC Encoded Transform must read encoded frames from `transformer.readable`, modify them as needed, and write them to `transformer.writable` in the same order, and without any duplication.
The `transformer.options` allow an appropriate transform function to be used, based on whether the encoded media frames are incoming or outgoing.
The transform is usually implemented by piping frames from the `readable` through one or more `TransformStream` instances to the `writable`, transforming them as needed.

The interface also provides methods for a sender to generate get a video encoder to generate a new keyframe, or for a receiver to request a new key frame from the sender's encoder (video encoders commonly send a key frame containing the full information needed to construct an image, and subsequently send delta frames containing just the information that has changed since the previous frame).

These methods are required in cases where a recipient would be unable to decode incoming frames until they receive a new key frame.
For example, a new recipient joining a conference call will not be able see video until they have received a new key frame, since delta frames can only be decoded if you have the last key frame and all subsequent delta frames.
Similarly, if frames are encrypted for a recipient, they will only be able to decode frames once they have received their first encrypted key frame.

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/API/RTCRtpScriptTransformer. Licence: CC BY-SA 2.5, code examples CC0.
