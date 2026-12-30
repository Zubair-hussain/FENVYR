# Navigator: contacts property

> This is experimental.

The **`contacts`** read-only property of the
`Navigator` interface returns a `ContactsManager` interface
which allows users to select entries from their contact list and share limited details
of the selected entries with a website or application.

## Value

A `ContactsManager` object. Two successive calls return the same object.

## Examples

The following code checks whether the Contact Picker API is supported.

```js
const supported = "contacts" in navigator && "ContactsManager" in window;
```

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/API/Navigator/contacts. Licence: CC BY-SA 2.5, code examples CC0.
