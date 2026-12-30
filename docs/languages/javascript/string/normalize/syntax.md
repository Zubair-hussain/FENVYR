# String.prototype.normalize(): Syntax

```js
normalize()
normalize(form)
```

### Parameters

- `form` (optional)
  - : One of `"NFC"`, `"NFD"`, `"NFKC"`, or
    `"NFKD"`, specifying the Unicode Normalization Form. If omitted or
    `undefined`, `"NFC"` is used.

    These values have the following meanings:
    - `"NFC"`
      - : Canonical Decomposition, followed by Canonical Composition.
    - `"NFD"`
      - : Canonical Decomposition.
    - `"NFKC"`
      - : Compatibility Decomposition, followed by Canonical Composition.
    - `"NFKD"`
      - : Compatibility Decomposition.

### Return value

A string containing the Unicode Normalization Form of the given string.

### Exceptions

- `RangeError`
  - : Thrown if `form` isn't one of the values
    specified above.

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/JavaScript/Reference/Global_Objects/String/normalize. Licence: CC BY-SA 2.5, code examples CC0.
