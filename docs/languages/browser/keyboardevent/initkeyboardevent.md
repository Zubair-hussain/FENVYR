# KeyboardEvent: initKeyboardEvent() method

The **`KeyboardEvent.initKeyboardEvent()`** method initializes
the attributes of a keyboard event object. This method was introduced in draft of DOM
Level 3 Events, but deprecated in newer draft. Gecko won't support this feature since
implementing this method as experimental broke existing web apps (see [Firefox bug 999645](https://bugzil.la/999645)).
Web applications should use constructor instead of this if it's available.

## Syntax

```js
initKeyboardEvent(type, canBubble, cancelable,
                  view, key, location, ctrlKey,
                  altKey, shiftKey, metaKey)
```

### Parameters

- `type`
  - : The type of keyboard event; browsers always set it to one of `keydown`,
    `keypress`, or `keyup`.
- `canBubble` (optional)
  - : Indicates whether or not the event can bubble. Defaults to `false`.
- `cancelable` (optional)
  - : Indicates whether or not the event can be canceled. Defaults to `false`.
- `view` (optional)
  - : The WindowProxy it is associated to. Defaults to `null`.
- `key` (optional)
  - : The value of the key attribute. Defaults to `""`.
- `location` (optional)
  - : The value of the location attribute. Defaults to `0`.
- `ctrlKey` (optional)
  - : Indicates whether the control key modifier is active. Defaults to `false`.
- `altKey` (optional)
  - : Indicates whether the alt key modifier is active. Defaults to `false`.
- `shiftKey` (optional)
  - : Indicates whether the shift key modifier is active. Defaults to `false`.
- `metaKey` (optional)
  - : Indicates whether the meta key modifier is active. Defaults to `false`.

### Return value

None (`undefined`).

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/API/KeyboardEvent/initKeyboardEvent. Licence: CC BY-SA 2.5, code examples CC0.
