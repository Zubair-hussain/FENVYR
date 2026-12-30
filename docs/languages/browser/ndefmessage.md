# NDEFMessage

> This is experimental.

The **`NDEFMessage`** interface of the [Web NFC API](https://developer.mozilla.org/en-US/docs/Web/API/Web_NFC_API) represents the content of an NDEF message that has been read from or could be written to an NFC tag. An instance is acquired by calling the `NDEFMessage()` constructor or from the `NDEFReadingEvent.message` property, which is passed to the `reading` event.

## Constructor

- `NDEFMessage()` (experimental)
  - : Creates a new `NDEFMessage` object, initialized with the given NDEF records.

## Attributes

- `NDEFMessage.records` (read-only) (experimental)
  - : Returns the list of NDEF records contained in the message.

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/API/NDEFMessage. Licence: CC BY-SA 2.5, code examples CC0.
