# RTCIceCandidatePair

> This is experimental.

The **`RTCIceCandidatePair`** dictionary describes a pair of ICE candidates which together comprise a description of a viable connection between two WebRTC endpoints. It is used as the return value from `RTCIceTransport.getSelectedCandidatePair()` to identify the currently-selected candidate pair identified by the ICE agent.

## Instance properties

- `local` (read-only) (experimental)
  - : An `RTCIceCandidate` describing the configuration of the local end of the connection.
- `remote` (read-only) (experimental)
  - : The **`RTCIceCandidate`** describing the configuration of the remote end of the connection.

## Examples

See [`RTCIceTransport.onselectedcandidatepairchange`](https://developer.mozilla.org/en-US/docs/Web/API/RTCIceTransport/selectedcandidatepairchange_event#examples) for example code.

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/API/RTCIceCandidatePair. Licence: CC BY-SA 2.5, code examples CC0.
