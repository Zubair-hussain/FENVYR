# WebRTC API: WebRTC reference

Because WebRTC provides interfaces that work together to accomplish a variety of tasks, we have divided up the reference by category. Please see the sidebar for an alphabetical list.

### Connection setup and management

These interfaces, dictionaries, and types are used to set up, open, and manage WebRTC connections. Included are interfaces representing peer media connections, data channels, and interfaces used when exchanging information on the capabilities of each peer in order to select the best possible configuration for a two-way media connection.

#### Interfaces

- `RTCPeerConnection`
  - : Represents a WebRTC connection between the local computer and a remote peer. It is used to handle efficient streaming of data between the two peers.
- `RTCDataChannel`
  - : Represents a bi-directional data channel between two peers of a connection.
- `RTCDataChannelEvent`
  - : Represents events that occur while attaching a `RTCDataChannel` to a `RTCPeerConnection`. The only event sent with this interface is `datachannel`.
- `RTCSessionDescription`
  - : Represents the parameters of a session. Each `RTCSessionDescription` consists of a description `type` indicating which part of the offer/answer negotiation process it describes and of the SDP descriptor of the session.
- `RTCStatsReport`
  - : Provides information detailing statistics for a connection or for an individual track on the connection; the report can be obtained by calling `RTCPeerConnection.getStats()`.
- `RTCIceCandidate`
  - : Represents a candidate Interactive Connectivity Establishment (ICE) configuration for establishing an `RTCPeerConnection`.
- `RTCIceTransport`
  - : Represents information about an ICE transport.
- `RTCPeerConnectionIceEvent`
  - : Represents events that occur in relation to ICE candidates with the target, usually an `RTCPeerConnection`. Only one event is of this type: `icecandidate`.
- `RTCRtpSender`
  - : Manages the encoding and transmission of data for a `MediaStreamTrack` on an `RTCPeerConnection`.
- `RTCRtpReceiver`
  - : Manages the reception and decoding of data for a `MediaStreamTrack` on an `RTCPeerConnection`.
- `RTCTrackEvent`
  - : The interface used to represent a `track` event, which indicates that an `RTCRtpReceiver` object was added to the `RTCPeerConnection` object, indicating that a new incoming `MediaStreamTrack` was created and added to the `RTCPeerConnection`.
- `RTCSctpTransport`
  - : Provides information which describes a Stream Control Transmission Protocol (**SCTP**) transport and also provides a way to access the underlying Datagram Transport Layer Security (**DTLS**) transport over which SCTP packets for all of an [`RTCPeerConnection`](https://developer.mozilla.org/en-US/docs/Web/API/RTCPeerConnection)'s data channels are sent and received.

#### Events

- `bufferedamountlow`
  - : The amount of data currently buffered by the data channel—as indicated by its `bufferedAmount` property—has decreased to be at or below the channel's minimum buffered data size, as specified by `bufferedAmountLowThreshold`.
- `close`
  - : The data channel has completed the closing process and is now in the `closed` state. Its underlying data transport is completely closed at this point. You can be notified _before_ closing completes by watching for the `closing` event instead.
- `closing`
  - : The `RTCDataChannel` has transitioned to the `closing` state, indicating that it will be closed soon. You can detect the completion of the closing process by watching for the `close` event.
- `connectionstatechange`
  - : The connection's state, which can be accessed in `connectionState`, has changed.
- `datachannel`
  - : A new `RTCDataChannel` is available following the remote peer opening a new data channel. This event's type is `RTCDataChannelEvent`.
- `error`
  - : An `RTCErrorEvent` indicating that an error occurred on the data channel.
- `error`
  - : An `RTCErrorEvent` indicating that an error occurred on the `RTCDtlsTransport`. This error will be either `dtls-failure` or `fingerprint-failure`.
- `gatheringstatechange`
  - : The `RTCIceTransport`'s gathering state has changed.
- `icecandidate`
  - : An `RTCPeerConnectionIceEvent` which is sent whenever the local device has identified a new ICE candidate which needs to be added to the local peer by calling `setLocalDescription()`.
- `icecandidateerror`
  - : An `RTCPeerConnectionIceErrorEvent` indicating that an error has occurred while gathering ICE candidates.
- `iceconnectionstatechange`
  - : Sent to an `RTCPeerConnection` when its ICE connection's state—found in the `iceConnectionState` property—changes.
- `icegatheringstatechange`
  - : Sent to an `RTCPeerConnection` when its ICE gathering state—found in the `iceGatheringState` property—changes.
- `message`
  - : A message has been received on the data channel. The event is of type `MessageEvent`.
- `negotiationneeded`
  - : Informs the `RTCPeerConnection` that it needs to perform session negotiation by calling `createOffer()` followed by `setLocalDescription()`.
- `open`
  - : The underlying data transport for the `RTCDataChannel` has been successfully opened or re-opened.
- `selectedcandidatepairchange`
  - : The currently-selected pair of ICE candidates has changed for the `RTCIceTransport` on which the event is fired.
- `track`
  - : The `track` event, of type `RTCTrackEvent` is sent to an `RTCPeerConnection` when a new track is added to the connection following the successful negotiation of the media's streaming.
- `signalingstatechange`
  - : Sent to the peer connection when its `signalingState` has changed. This happens as a result of a call to either `setLocalDescription()` or `setRemoteDescription()`.
- `statechange`
  - : The state of the `RTCDtlsTransport` has changed.
- `statechange`
  - : The state of the `RTCIceTransport` has changed.
- `statechange`
  - : The state of the `RTCSctpTransport` has changed.
- `rtctransform`
  - : An encoded video or audio frame is ready to process using a transform stream in a worker.

#### Types

- `RTCSctpTransport.state`
  - : Indicates the state of an `RTCSctpTransport` instance.

### Identity and security

These APIs are used to manage user identity and security, in order to authenticate the user for a connection.

- `RTCIdentityProvider`
  - : Enables a user agent is able to request that an identity assertion be generated or validated.
- `RTCIdentityAssertion`
  - : Represents the identity of the remote peer of the current connection. If no peer has yet been set and verified this interface returns `null`. Once set it can't be changed.
- `RTCIdentityProviderRegistrar`
  - : Registers an identity provider (idP).
- `RTCCertificate`
  - : Represents a certificate that an `RTCPeerConnection` uses to authenticate.

### Telephony

These interfaces and events are related to interactivity with Public-Switched Telephone Networks (PSTNs). They're primarily used to send tone dialing sounds—or packets representing those tones—across the network to the remote peer.

#### Interfaces

- `RTCDTMFSender`
  - : Manages the encoding and transmission of Dual-Tone Multi-Frequency (DTMF) signaling for an `RTCPeerConnection`.
- `RTCDTMFToneChangeEvent`
  - : Used by the `tonechange` event to indicate that a DTMF tone has either begun or ended. This event does not bubble (except where otherwise stated) and is not cancelable (except where otherwise stated).

#### Events

- `tonechange`
  - : Either a new DTMF tone has begun to play over the connection, or the last tone in the `RTCDTMFSender`'s `toneBuffer` has been sent and the buffer is now empty. The event's type is `RTCDTMFToneChangeEvent`.

### Encoded Transforms

These interfaces and events are used to process incoming and outgoing encoded video and audio frames using a transform stream running in a worker.

#### Interfaces

- `RTCRtpScriptTransform`
  - : An interface for inserting transform stream(s) running in a worker into the RTC pipeline.
- `RTCRtpScriptTransformer`
  - : The worker-side counterpart of an `RTCRtpScriptTransform` that passes options from the main thread, along with a readable stream and writeable stream that can be used to pipe encoded frames through a `TransformStream`.
- `RTCEncodedVideoFrame`
  - : Represents an encoded video frame to be transformed in the RTC pipeline.
- `RTCEncodedAudioFrame`
  - : Represents an encoded audio frame to be transformed in the RTC pipeline.

#### Properties

- `RTCRtpReceiver.transform`
  - : A property used to insert a transform stream into the receiver pipeline for incoming encoded video and audio frames.
- `RTCRtpSender.transform`
  - : A property used to insert a transform stream into the sender pipeline for outgoing encoded video and audio frames.

#### Events

- `rtctransform`
  - : An RTC transform is ready to run in the worker, or an encoded video or audio frame is ready to process.

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/API/WebRTC_API. Licence: CC BY-SA 2.5, code examples CC0.
