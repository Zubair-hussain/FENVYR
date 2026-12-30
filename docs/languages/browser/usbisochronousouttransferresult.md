# USBIsochronousOutTransferResult

> This is experimental.

The `USBIsochronousOutTransferResult` interface of the [WebUSB API](https://developer.mozilla.org/en-US/docs/Web/API/WebUSB_API) provides the result from a call to the `isochronousTransferOut()` method of the `USBDevice` interface. It represents the result from requesting a transfer of data from the USB host to the USB device.

## Constructor

- `USBIsochronousOutTransferResult()` (experimental)
  - : Creates a new `USBIsochronousOutTransferResult` object with the provided `packet` field.

## Instance properties

- `USBIsochronousOutTransferResult.packets` (read-only) (experimental)
  - : Returns an array of `USBIsochronousOutTransferPacket` objects containing the result of each request to send a packet to the device.

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/API/USBIsochronousOutTransferResult. Licence: CC BY-SA 2.5, code examples CC0.
