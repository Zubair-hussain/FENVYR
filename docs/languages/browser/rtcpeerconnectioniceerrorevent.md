# RTCPeerConnectionIceErrorEvent

The **`RTCPeerConnectionIceErrorEvent`** interface of the [WebRTC API](https://developer.mozilla.org/en-US/docs/Web/API/WebRTC_API) describes an error that occurred while handling ICE negotiation through a STUN or TURN server.

It inherits from the `Event` interface, adding details that are relevant to errors in ICE negotiations.

The `icecandidateerror` event fired at `RTCPeerConnection` is an instance of this object.

## Constructor

- `RTCPeerConnectionIceErrorEvent()`
  - : Creates and returns a new `RTCPeerConnectionIceErrorEvent` object, with its `type` and other properties initialized as specified in the parameters.
    You will not normally create an object of this type yourself.

## Instance properties

_The `RTCPeerConnectionIceErrorEvent` interface includes the properties found on the `Event` interface, as well as the following properties:_

- `address` (read-only)
  - : A string providing the local IP address used to communicate with the STUN or TURN server being used to negotiate the connection, or `null` if the local IP address has not yet been exposed as part of a local ICE candidate.
- `errorCode` (read-only)
  - : A positive integer value stating the numeric [STUN error code](https://www.iana.org/assignments/stun-parameters#stun-parameters-6) returned by the STUN or TURN server, or 701 if no host candidate can reach the server.
- `errorText` (read-only)
  - : A string containing the STUN reason text returned by the STUN or TURN server, or a browser-specific string explaining why communication with the server could not be established.
- `port` (read-only)
  - : A positive integer value giving the port number over which communication with the STUN or TURN server is taking place, using the IP address given in [`address`](https://developer.mozilla.org/en-US/docs/Web/API/RTCPeerConnectionIceErrorEvent/address).
    This is `null` if the connection hasn't been established (that is, if `address` is `null`).
- `url` (read-only)
  - : A string indicating the URL of the STUN or TURN server with which the error occurred.

## Instance methods

_`RTCPeerConnectionIceErrorEvent` has no methods other than any provided by the parent interface, `Event`._

## Examples

See [Examples](https://developer.mozilla.org/en-US/docs/Web/API/RTCPeerConnection/icecandidateerror_event#examples) in `icecandidateerror`.

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/API/RTCPeerConnectionIceErrorEvent. Licence: CC BY-SA 2.5, code examples CC0.
