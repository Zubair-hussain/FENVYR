# URLSearchParams: keys() method

The **`keys()`** method of the `URLSearchParams`
interface returns an `iterator` allowing iteration
through all keys contained in this object. The keys are strings.

## Syntax

```js
keys()
```

### Parameters

None.

### Return value

Returns an `iterator`.

## Examples

```js
// Create a test URLSearchParams object
const searchParams = new URLSearchParams("key1=value1&key2=value2");

// Display the keys
for (const key of searchParams.keys()) {
  console.log(key);
}
```

The result is:

```plain
key1
key2
```

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/API/URLSearchParams/keys. Licence: CC BY-SA 2.5, code examples CC0.
