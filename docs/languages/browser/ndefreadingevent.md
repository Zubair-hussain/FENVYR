# NDEFReadingEvent

> This is experimental.

The **`NDEFReadingEvent`** interface of the [Web NFC API](https://developer.mozilla.org/en-US/docs/Web/API/Web_NFC_API) represents events dispatched on new NFC readings obtained by `NDEFReader`.

## Constructor

- `NDEFReadingEvent.NDEFReadingEvent()` (experimental)
  - : Creates a new `NDEFReadingEvent`.

## Instance properties

_Inherits properties from its parent, `Event`_.

- `NDEFReadingEvent.message` (read-only) (experimental)
  - : Returns an `NDEFMessage` object containing the received message.
- `NDEFReadingEvent.serialNumber` (read-only) (experimental)
  - : Returns the serial number of the device, which is used for anti-collision and identification, or an empty string if no serial number is available.

## Instance methods

_Inherits methods from its parent, `Event`_.

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/API/NDEFReadingEvent. Licence: CC BY-SA 2.5, code examples CC0.
