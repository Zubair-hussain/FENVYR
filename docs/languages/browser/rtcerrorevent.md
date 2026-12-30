# RTCErrorEvent

The **`RTCErrorEvent`** interface of the [WebRTC API](https://developer.mozilla.org/en-US/docs/Web/API/WebRTC_API) represents an error event sent to a WebRTC object.
It inherits from the standard `Event` interface, adding RTC-specific information describing the error.

The `error` events fired at `RTCDataChannel` and `RTCDtlsTransport` are instances of this object.

> [!NOTE]
> WebRTC defines other error event interfaces, such as `RTCPeerConnectionIceErrorEvent`, which are used for errors that have other special information sharing requirements.

## Constructor

- `RTCErrorEvent()`
  - : Creates and returns a new `RTCErrorEvent` object.

## Instance properties

_Also inherits properties from its parent interface, `Event`._

- `error` (read-only)
  - : An `RTCError` object specifying RTC-specific information about the error.
    This includes information such as the error type and cause, and the location that triggered the error.

## Instance methods

_Only inherits methods from its parent interface, `Event`._

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/API/RTCErrorEvent. Licence: CC BY-SA 2.5, code examples CC0.
