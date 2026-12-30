# FormData: delete() method

The **`delete()`** method of the `FormData` interface deletes a key and its value(s) from a `FormData` object.

## Syntax

```js
delete(name)
```

### Parameters

- `name`
  - : The name of the key you want to delete.

### Return value

None (`undefined`).

## Examples

You can delete a key and its values using `delete()`:

```js
formData.delete("username");
```

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/API/FormData/delete. Licence: CC BY-SA 2.5, code examples CC0.
