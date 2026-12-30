# Storage: removeItem() method

The **`removeItem()`** method of the `Storage`
interface, when passed a key name, will remove that key from the given
`Storage` object if it exists.
The **`Storage`** interface of the [Web Storage API](https://developer.mozilla.org/en-US/docs/Web/API/Web_Storage_API) provides access to a
particular domain's session or local storage.

If there is no item associated with the given key, this method will do nothing.

## Syntax

```js
removeItem(keyName)
```

### Parameters

- `keyName`
  - : A string containing the name of the key you want to remove.

### Return value

None (`undefined`).

## Examples

The following function creates three data items inside local storage, then removes the
`image` data item.

```js
function populateStorage() {
  localStorage.setItem("bgcolor", "red");
  localStorage.setItem("font", "Helvetica");
  localStorage.setItem("image", "myCat.png");

  localStorage.removeItem("image");
}
```

We can do the same for the session storage.

```js
function populateStorage() {
  sessionStorage.setItem("bgcolor", "red");
  sessionStorage.setItem("font", "Helvetica");
  sessionStorage.setItem("image", "myCat.png");

  sessionStorage.removeItem("image");
}
```

> [!NOTE]
> To see this used within a real-world example, see our [Web Storage Demo](https://mdn.github.io/dom-examples/web-storage/).

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/API/Storage/removeItem. Licence: CC BY-SA 2.5, code examples CC0.
