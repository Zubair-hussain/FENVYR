# RTCPeerConnection: Events

Listen to these events using `addEventListener()` or by assigning an event listener to the `oneventname` property of this interface.

- `connectionstatechange`
  - : Sent when the overall connectivity status of the `RTCPeerConnection` changes.
- `datachannel`
  - : Sent when the remote peer adds an `RTCDataChannel` to the connection.
- `icecandidate`
  - : Sent to request that the specified candidate be transmitted to the remote peer.
- `icecandidateerror`
  - : Sent to the connection if an error occurred during ICE candidate gathering. The event describes the error.
- `iceconnectionstatechange`
  - : Sent when the state of the ICE connection changes, such as when it disconnects.
- `icegatheringstatechange`
  - : Sent when the ICE layer's gathering state, reflected by `iceGatheringState`, changes.
    This indicates whether ICE negotiation has not yet begun (`new`), has begun gathering candidates (`gathering`), or has completed (`complete`).
- `negotiationneeded`
  - : Sent when negotiation or renegotiation of the ICE connection needs to be performed;
    this can happen both when first opening a connection and when it is necessary to adapt to changing network conditions.
    The receiver should respond by creating an offer and sending it to the other peer.
- `signalingstatechange`
  - : Sent when the connection's ICE signaling state changes.
- `track`
  - : Sent after a new track has been added to one of the `RTCRtpReceiver` instances which comprise the connection.

### Obsolete events

- `addstream` (deprecated) (not standard)
  - : Sent when a new `MediaStream` has been added to the connection.
    Instead of listening for this obsolete event, you should listen for `track` events;
    one is sent for each `MediaStreamTrack` added to the connection.
- `removestream` (deprecated) (not standard)
  - : Sent when a `MediaStream` is removed from the connection.
    Instead of listening for this obsolete event, you should listen for `removetrack` events on each stream.

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/API/RTCPeerConnection. Licence: CC BY-SA 2.5, code examples CC0.
