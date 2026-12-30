# JSON.parse(): Syntax

```js
JSON.parse(text)
JSON.parse(text, reviver)
```

### Parameters

- `text`
  - : The string to parse as JSON. See the `JSON` object for a description of JSON syntax.
- `reviver` (optional)
  - : If a function, this prescribes how each value originally produced by parsing is transformed before being returned. Non-callable values are ignored. The function is called with the following arguments:
    - `key`
      - : The key associated with the value.
    - `value`
      - : The value produced by parsing.
    - `context`
      - : A context object that holds state relevant to the current expression being revived. It is a new object for each invocation of the reviver function.
        - `source` (optional)
          - : The original JSON string representing this value. This property is only present when reviving primitive values, but not when `value` is an object or array.

### Return value

The `Object`, `Array`, string, number, boolean, or `null` value corresponding to the given JSON `text`.

### Exceptions

- `SyntaxError`
  - : Thrown if the string to parse is not valid JSON.

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/JavaScript/Reference/Global_Objects/JSON/parse. Licence: CC BY-SA 2.5, code examples CC0.
