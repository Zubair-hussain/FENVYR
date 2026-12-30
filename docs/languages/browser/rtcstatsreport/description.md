# RTCStatsReport: Description

A `Promise` that resolves to an `RTCStatsReport` is returned from the `RTCRtpReceiver.getStats()`, `RTCRtpSender.getStats()` and `RTCPeerConnection.getStats()` methods.
Calling `getStats()` on an `RTCPeerConnection` lets you specify whether you wish to obtain outbound statistics, inbound statistics, or statistics for the whole connection.
The `RTCRtpReceiver` and `RTCRtpSender` versions of `getStats()` only return inbound and outbound statistics, respectively.

The statistics report is a read-only [`Map`-like](https://developer.mozilla.org/en-US/docs/Web/JavaScript/Reference/Global_Objects/Map) object: an ordered dictionary, where the properties are `id` strings that uniquely identify the WebRTC object that was inspected to produce a particular set of statistics, and the value is a dictionary object containing those statistics.
A `RTCStatsReport` can be iterated and used the same ways as a read-only `Map`.

The report may contain many different categories of statistics, including inbound and outbound statistics for both the current and remote ends of the peer connection, information about codecs, certificates and media used, and so on.
Each category of statistic is provided in a different type of statistics dictionary object, which can be identified from its [`type`](#type) property.

### Common instance properties

All the dictionary types have the following properties:

- `id`
  - : A string that uniquely identifies the object was monitored to produce the set of statistics.
    This value persists across reports for (at least) the lifetime of the connection.
    Note however that for some statistics the ID may vary between browsers and for subsequent connections, even to the same peer.
- `timestamp`
  - : A high resolution timestamp object (`DOMHighResTimeStamp`) object indicating the time at which the sample was taken.
    Many reported statistics are cumulative values; the timestamp allows rates and averages to be calculated between any two reports, at any desired reporting rate.
- `type`
  - : A string with a value that indicates the type of statistics that the object contains, such as `candidate-pair`, `inbound-rtp`, `certificate`, and so on.
    The [types of statistics and their corresponding objects](#the_statistic_types) are listed below.

Users typically iterate a `RTCStatsReport`, using a `forEach()` or [`for...of`](https://developer.mozilla.org/en-US/docs/Web/JavaScript/Reference/Statements/for...of) loop, selecting the statistics of interest using the `type` property.
Once a particular statistic object has been identified using its `type`, the `id` property can subsequently be used with `get()` to obtain the same statistic report at a different time.

The timestamp can be used to calculate average values for statistics that accumulate over the lifetime of a connection.

### The statistic types

The statistics `type` values and their corresponding dictionaries are listed below.

| type                  | Dictionary                                                               | Description                                                                                                                                                                                                |
| --------------------- | ------------------------------------------------------------------------ | ---------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| `candidate-pair`      | `RTCIceCandidatePairStats`                                  | Statistics describing the change from one `RTCIceTransport` to another, such as during an [ICE restart](https://developer.mozilla.org/en-US/docs/Web/API/WebRTC_API/Session_lifetime#ice_restart).                         |
| `certificate`         | `RTCCertificateStats`                                       | Statistics about a certificate being used by an `RTCIceTransport`.                                                                                                                            |
| `codec`               | `RTCCodecStats`                                             | Statistics about a specific codec being used by streams being sent or received by this connection.                                                                                                         |
| `data-channel`        | `RTCDataChannelStats`                                       | Statistics related to one `RTCDataChannel` on the connection.                                                                                                                                 |
| `inbound-rtp`         | `RTCInboundRtpStreamStats`                                  | Statistics describing the state of one of the connection's inbound data streams.                                                                                                                           |
| `local-candidate`     | `RTCIceCandidateStats`                                      | Statistics about a local ICE candidate associated with the connection's `RTCIceTransport`s.                                                                                                   |
| `media-source`        | `RTCAudioSourceStats` or `RTCVideoSourceStats` | Statistics about the media produced by the `MediaStreamTrack` attached to an RTP sender. The dictionary this key maps to depends on the track's `kind`. |
| `outbound-rtp`        | `RTCOutboundRtpStreamStats`                                 | Statistics describing the state of one of the outbound data streams on this connection.                                                                                                                    |
| `peer-connection`     | `RTCPeerConnectionStats`                                    | Statistics describing the state of the `RTCPeerConnection`.                                                                                                                                   |
| `remote-candidate`    | `RTCIceCandidateStats`                                      | Statistics about a remote ICE candidate associated with the connection's `RTCIceTransport`s.                                                                                                  |
| `remote-inbound-rtp`  | `RTCRemoteInboundRtpStreamStats`                            | Statistics describing the state of the inbound data stream from the perspective of the remote peer.                                                                                                        |
| `remote-outbound-rtp` | `RTCRemoteOutboundRtpStreamStats`                           | Statistics describing the state of the outbound data stream from the perspective of the remote peer.                                                                                                       |
| `transport`           | `RTCTransportStats`                                         | Statistics about a transport used by the connection.                                                                                                                                                       |

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/API/RTCStatsReport. Licence: CC BY-SA 2.5, code examples CC0.
