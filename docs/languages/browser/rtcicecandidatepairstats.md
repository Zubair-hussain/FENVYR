# RTCIceCandidatePairStats

The **`RTCIceCandidatePairStats`** dictionary of the [WebRTC API](https://developer.mozilla.org/en-US/docs/Web/API/WebRTC_API) is used to report statistics that provide insight into the quality and performance of an `RTCPeerConnection` while connected and configured as described by the specified pair of ICE candidates.

The statistics can be obtained by iterating the `RTCStatsReport` returned by `RTCPeerConnection.getStats()` until you find an entry with the [`type`](https://developer.mozilla.org/en-US/docs/Web/API/RTCIceCandidatePairStats/type) of `"candidate-pair"`.

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/API/RTCIceCandidatePairStats. Licence: CC BY-SA 2.5, code examples CC0.
