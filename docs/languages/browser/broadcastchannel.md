# BroadcastChannel

The **`BroadcastChannel`** interface represents a named channel that any browsing context of a given origin can subscribe to. It allows communication between different documents (in different windows, tabs, frames or iframes) of the same origin. Messages are broadcasted via a `message` event fired at all `BroadcastChannel` objects listening to the channel, except the object that sent the message.

## Constructor

- `BroadcastChannel()`
  - : Creates an object linking to the named channel.

## Instance properties

_This interface also inherits properties from its parent, `EventTarget`._

- `BroadcastChannel.name` (read-only)
  - : Returns a string, the name of the channel.

## Instance methods

_This interface also inherits methods from its parent, `EventTarget`._

- `BroadcastChannel.postMessage()`
  - : Sends the message, of any type of object, to each `BroadcastChannel` object listening to the same channel.
- `BroadcastChannel.close()`
  - : Closes the channel object, indicating it won't get any new messages, and allowing it to be, eventually, garbage collected.

## Events

_This interface also inherits events from its parent, `EventTarget`._

- `message`
  - : Fired when a message arrives on the channel.
    Also available via the `onmessage` property.
- `messageerror`
  - : Fired when a message arrives that can't be deserialized.
    Also available via the `onmessageerror` property.

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/API/BroadcastChannel. Licence: CC BY-SA 2.5, code examples CC0.
