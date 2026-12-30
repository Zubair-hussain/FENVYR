# USBIsochronousInTransferResult

> This is experimental.

The `USBIsochronousInTransferResult` interface of the [WebUSB API](https://developer.mozilla.org/en-US/docs/Web/API/WebUSB_API) provides the result from a call to the `isochronousTransferIn()` method of the `USBDevice` interface. It represents the result from requesting a transfer of data from the USB device to the USB host.

## Constructor

- `USBIsochronousInTransferResult()` (experimental)
  - : Creates a new `USBIsochronousInTransferResult` object with the provided `packets` and `data` fields.

## Instance properties

- `USBIsochronousInTransferResult.data` (read-only) (experimental)
  - : Returns a `DataView` object containing the data received from the device. This is the combined data from all packets. See the individual `DataView` objects in the `packets` array for the portion of this buffer containing data from each packet.
- `USBIsochronousInTransferResult.packets` (read-only) (experimental)
  - : Returns an array of `USBIsochronousInTransferPacket` objects containing the result of each request to receive a packet from the device.

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/API/USBIsochronousInTransferResult. Licence: CC BY-SA 2.5, code examples CC0.
