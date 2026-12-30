# RTCDataChannelEvent

The **`RTCDataChannelEvent`** interface
represents an event related to a specific `RTCDataChannel`.

## Constructor

- `RTCDataChannelEvent()`
  - : Creates a new `RTCDataChannelEvent`.

## Instance properties

_Also inherits properties from `Event`._

- `channel` (read-only)
  - : Returns the `RTCDataChannel` associated with the event.

## Examples

In this example, the `datachannel` event handler is set up to save the data channel reference and set up handlers for the events which need to be monitored. The `channel` property provides the `RTCDataChannel` representing the connection to the other peer.

```js
pc.ondatachannel = (event) => {
  inboundDataChannel = event.channel;
  inboundDataChannel.onmessage = handleIncomingMessage;
  inboundDataChannel.onopen = handleChannelOpen;
  inboundDataChannel.onclose = handleChannelClose;
};
```

See [A simple RTCDataChannel sample](https://developer.mozilla.org/en-US/docs/Web/API/WebRTC_API/Simple_RTCDataChannel_sample) for another, more complete, example of how to use data channels.

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/API/RTCDataChannelEvent. Licence: CC BY-SA 2.5, code examples CC0.
