# FormData: keys() method

The **`FormData.keys()`** method returns an [iterator](https://developer.mozilla.org/en-US/docs/Web/JavaScript/Reference/Iteration_protocols) which iterates through all keys contained in the `FormData`. The keys are strings.

> [!NOTE]
> Unlike [`Map`](https://developer.mozilla.org/en-US/docs/Web/JavaScript/Reference/Global_Objects/Map) keys, `FormData` keys are not necessarily unique. A form can contain multiple elements with the same name, so the same key may appear more than once while iterating. To retrieve all values associated with a single key, use the `getAll()` method (or `get()` for only the first value).

## Syntax

```js
keys()
```

### Parameters

None.

### Return value

An [`iterator`](https://developer.mozilla.org/en-US/docs/Web/JavaScript/Reference/Iteration_protocols) of `FormData`'s keys.

## Examples

```js
const formData = new FormData();
formData.append("key1", "value1");
formData.append("key2", "value2");

// Display the keys
for (const key of formData.keys()) {
  console.log(key);
}
```

The result is:

```plain
key1
key2
```

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/API/FormData/keys. Licence: CC BY-SA 2.5, code examples CC0.
