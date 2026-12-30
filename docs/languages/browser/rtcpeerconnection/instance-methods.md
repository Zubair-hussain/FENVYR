# RTCPeerConnection: Instance methods

_Also inherits methods from `EventTarget`._

- `addIceCandidate()`
  - : Adds a new remote candidate to the `RTCPeerConnection`'s remote description, which describes the state of the remote end of the connection.
- `addTrack()`
  - : Adds a new `MediaStreamTrack` to the set of tracks which will be transmitted to the other peer.
- `addTransceiver()`
  - : Creates a new `RTCRtpTransceiver` and adds it to the set of transceivers associated with the connection.
    Each transceiver represents a bidirectional stream, with both an `RTCRtpSender` and an `RTCRtpReceiver` associated with it.
- `close()`
  - : Closes the current peer connection.
- `createAnswer()`
  - : Initiates the creation of an SDP answer to an offer received from a remote peer during the offer/answer negotiation of a WebRTC connection.
    The answer contains information about any media already attached to the session, codecs and options supported by the browser, and any ICE candidates already gathered.
- `createDataChannel()`
  - : Initiates the creation a new channel linked with the remote peer, over which any kind of data may be transmitted.
    This can be useful for back-channel content, such as images, file transfer, text chat, game update packets, and so forth.
- `createOffer()`
  - : Initiates the creation of an SDP offer for the purpose of starting a new WebRTC connection to a remote peer.
    The SDP offer includes information about any `MediaStreamTrack` objects already attached to the WebRTC session, codec, and options supported by the browser, as well as any candidates already gathered by the ICE agent, for the purpose of being sent over the signaling channel to a potential peer to request a connection or to update the configuration of an existing connection.
- `getConfiguration()`
  - : Returns an object which indicates the current configuration of the connection.
- `getIdentityAssertion()`
  - : Initiates the gathering of an identity assertion and returns a `Promise` which resolves to an identity assertion encoded as a string.
    This has an effect only if `signalingState` is not `closed`.
- `getReceivers()`
  - : Returns an array of `RTCRtpReceiver` objects, each of which represents one RTP receiver.
- `getSenders()`
  - : Returns an array of `RTCRtpSender` objects, each of which represents the RTP sender responsible for transmitting one track's data.
- `getStats()`
  - : Returns a `Promise` which resolves with data providing statistics about either the overall connection or about the specified `MediaStreamTrack`.
- `getTransceivers()`
  - : Returns a list of all the `RTCRtpTransceiver` objects being used to send and receive data on the connection.
- `removeTrack()`
  - : Tells the local end of the connection to stop sending media from the specified track, without actually removing the corresponding `RTCRtpSender` from the list of senders
    as reported by `getSenders()`.
    If the track is already stopped, or is not in the connection's senders list, this method has no effect.
- `restartIce()`
  - : Allows you to easily request that ICE candidate gathering be redone on both ends of the connection.
    This simplifies the process by allowing the same method to be used by either the caller or the receiver to trigger an ICE restart.
- `setConfiguration()`
  - : Sets the current configuration of the connection based on the values included in the specified object.
    This lets you change the ICE servers used by the connection and which transport policies to use.
- `setIdentityProvider()`
  - : Sets the Identity Provider (IdP) to the triplet given in parameter: its name, the protocol used to communicate with it and a username.
    The protocol and the username are optional.
- `setLocalDescription()`
  - : Changes the local description associated with the connection.
    This description specifies the properties of the local end of the connection, including the media format.
    It returns a `Promise` which is fulfilled once the description has been changed, asynchronously.
- `setRemoteDescription()`
  - : Sets the specified session description as the remote peer's current offer or answer.
    The description specifies the properties of the remote end of the connection, including the media format.
    It returns a `Promise` which is fulfilled once the description has been changed, asynchronously.

### Obsolete methods

- `addStream()` (deprecated) (not standard)
  - : Adds a `MediaStream` as a local source of audio or video.
    Instead of using this obsolete method, you should instead use `addTrack()` once for each track you wish to send to the remote peer.
- `createDTMFSender()` (deprecated) (not standard)
  - : Creates a new `RTCDTMFSender`, associated to a specific `MediaStreamTrack`, that will be able to send DTMF phone signaling over the connection.
- `removeStream()` (deprecated) (not standard)
  - : Removes a `MediaStream` as a local source of audio or video.
    Because this method is obsolete, you should instead use `removeTrack()`.

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/API/RTCPeerConnection. Licence: CC BY-SA 2.5, code examples CC0.
