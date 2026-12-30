# FormData: values() method

The **`FormData.values()`** method returns an [iterator](https://developer.mozilla.org/en-US/docs/Web/JavaScript/Reference/Iteration_protocols) which iterates through all values contained in the `FormData`. The values are strings or `Blob` objects.

> [!NOTE]
> `FormData` keys are not necessarily unique. A form can contain multiple elements with the same name, so values sharing one key each appear while iterating. To retrieve all values associated with a single key, use the `getAll()` method (or `get()` for only the first value).

## Syntax

```js
values()
```

### Parameters

None.

### Return value

An [`iterator`](https://developer.mozilla.org/en-US/docs/Web/JavaScript/Reference/Iteration_protocols) of `FormData`'s values.

## Examples

```js
const formData = new FormData();
formData.append("key1", "value1");
formData.append("key2", "value2");

// Display the values
for (const value of formData.values()) {
  console.log(value);
}
```

The result is:

```plain
value1
value2
```

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/API/FormData/values. Licence: CC BY-SA 2.5, code examples CC0.
