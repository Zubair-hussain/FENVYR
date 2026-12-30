# PushMessageData

The **`PushMessageData`** interface of the [Push API](https://developer.mozilla.org/en-US/docs/Web/API/Push_API) provides methods which let you retrieve the push data sent by a server in various formats.

Unlike the similar methods in the [Fetch API](https://developer.mozilla.org/en-US/docs/Web/API/Fetch_API), which only allow the method to be invoked once, these methods can be called multiple times.

Messages received through the Push API are sent encrypted by push services and then automatically decrypted by browsers before they are made accessible through the methods of the `PushMessageData` interface.

## Instance properties

None.

## Instance methods

- `PushMessageData.arrayBuffer()`
  - : Extracts the data as an `ArrayBuffer` object.
- `PushMessageData.blob()`
  - : Extracts the data as a `Blob` object.
- `PushMessageData.bytes()`
  - : Extracts the data as a `Uint8Array` object.
- `PushMessageData.json()`
  - : Extracts the data as a [JSON](https://developer.mozilla.org/en-US/docs/Web/JavaScript/Reference/Global_Objects/JSON) object.
- `PushMessageData.text()`
  - : Extracts the data as a plain text string.

## Examples

```js
self.addEventListener("push", (event) => {
  const obj = event.data.json();

  if (obj.action === "subscribe" || obj.action === "unsubscribe") {
    fireNotification(obj, event);
    port.postMessage(obj);
  } else if (obj.action === "init" || obj.action === "chatMsg") {
    port.postMessage(obj);
  }
});
```

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/API/PushMessageData. Licence: CC BY-SA 2.5, code examples CC0.
