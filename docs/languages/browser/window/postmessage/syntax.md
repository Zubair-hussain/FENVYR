# Window: postMessage() method: Syntax

```js
postMessage(message)
postMessage(message, targetOrigin)
postMessage(message, targetOrigin, transfer)

postMessage(message, options)
```

### Parameters

- `message`
  - : Data to be dispatched to the other window. The data is serialized using the `structured clone algorithm`. This means you can pass a broad variety of data objects safely to the destination window without having to serialize them yourself.
- `targetOrigin` (optional)
  - : Specifies the [origin](https://developer.mozilla.org/en-US/docs/Glossary/Origin) the recipient window must have in order to receive the event. In order for the event to be dispatched, the origin must match exactly (including scheme, hostname, and port). If omitted, it defaults to `"/"`, which is the origin that is calling the method. This mechanism provides control over where messages are sent; for example, if `postMessage()` was used to transmit a password, it would be absolutely critical that this argument be a URI whose origin is the same as the intended receiver of the message containing the password, to prevent interception of the password by a malicious third party. `*` may also be provided, which means the message can be dispatched to a listener with any origin.
    > [!NOTE]
    > Always provide a specific `targetOrigin`, not `*`, if you know where the other window's document should be located. Failing to provide a specific target could disclose data to a malicious site.
    >
    > Because [`data:`](https://developer.mozilla.org/en-US/docs/Web/URI/Reference/Schemes/data) URLs have opaque origins, in order to send messages to a context with a `data:` URL, you must specify `"*"`.
- `transfer` (optional)
  - : An optional [array](https://developer.mozilla.org/en-US/docs/Web/JavaScript/Reference/Global_Objects/Array) of [transferable objects](https://developer.mozilla.org/en-US/docs/Web/API/Web_Workers_API/Transferable_objects) to transfer ownership of. The ownership of these objects is given to the destination side and they are no longer usable on the sending side. These transferable objects are not automatically sent; they must either be contained in the message or be accessible to the recipient via other means, such as `MessagePort` via `MessageEvent.ports`.
- `options` (optional)
  - : An optional object containing the following properties:
    - `transfer` (optional)
      - : Has the same meaning as the `transfer` parameter.
    - `targetOrigin` (optional)
      - : Has the same meaning as the `targetOrigin` parameter.

### Return value

None (`undefined`).

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/API/Window/postMessage. Licence: CC BY-SA 2.5, code examples CC0.
