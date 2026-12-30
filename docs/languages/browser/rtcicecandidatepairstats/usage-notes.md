# RTCIceCandidatePairStats: Usage notes

The currently-active ICE candidate pair—if any—can be obtained by calling the `RTCIceTransport` method `getSelectedCandidatePair()`, which returns an `RTCIceCandidatePair` object, or `null` if there isn't a pair selected.
The active candidate pair describes the current configuration of the two ends of the `RTCPeerConnection`.

Any candidate pair that isn't the active pair of candidates for a transport gets deleted if the `RTCIceTransport` performs an ICE restart, at which point the `state` of the ICE transport returns to `new` and negotiation starts once again.
For more information, see [ICE restart](https://developer.mozilla.org/en-US/docs/Web/API/WebRTC_API/Session_lifetime#ice_restart).

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/API/RTCIceCandidatePairStats. Licence: CC BY-SA 2.5, code examples CC0.
