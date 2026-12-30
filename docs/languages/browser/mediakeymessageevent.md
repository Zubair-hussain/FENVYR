# MediaKeyMessageEvent

The **`MediaKeyMessageEvent`** interface of the [Encrypted Media Extensions API](https://developer.mozilla.org/en-US/docs/Web/API/Encrypted_Media_Extensions_API) contains the content and related data when the content decryption module generates a message for the session.

## Constructor

- `MediaKeyMessageEvent()`
  - : Creates a new instance of `MediaKeyMessageEvent`.

## Instance properties

Inherits properties from its parent, `Event`.

- `MediaKeyMessageEvent.message` (read-only)
  - : Returns an `ArrayBuffer` with a message from the content decryption module. Messages vary by key system.
- `MediaKeyMessageEvent.messageType` (read-only)
  - : Indicates the type of message. May be one of `license-request`, `license-renewal`, `license-release`, or `individualization-request`.

## Instance methods

Inherits methods from its parent, `Event`.

## Examples

```js
// TBD
```

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/API/MediaKeyMessageEvent. Licence: CC BY-SA 2.5, code examples CC0.
