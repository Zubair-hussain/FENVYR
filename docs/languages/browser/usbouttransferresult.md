# USBOutTransferResult

> This is experimental.

The `USBOutTransferResult` interface of the [WebUSB API](https://developer.mozilla.org/en-US/docs/Web/API/WebUSB_API) provides the result from a call to the `transferOut()` and `controlTransferOut()` methods of the `USBDevice` interface. It represents the result from requesting a transfer of data from the USB host to the USB device.

## Constructor

- `USBOutTransferResult()` (experimental)
  - : Creates a new `USBOutTransferResult` object with the provided `status` and `bytesWritten` fields.

## Instance properties

- `USBOutTransferResult.bytesWritten` (read-only) (experimental)
  - : Returns the number of bytes from the transfer request that were sent to the device.
- `USBOutTransferResult.status` (read-only) (experimental)
  - : Returns the status of the transfer request, one of:
    - `"ok"` - The transfer was successful.
    - `"stall"` - The device indicated an error by generating a stall condition on the endpoint. A stall on a bulk or interrupt endpoint must be cleared by calling `clearHalt()` before `transferOut()` can be called again.

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/API/USBOutTransferResult. Licence: CC BY-SA 2.5, code examples CC0.
