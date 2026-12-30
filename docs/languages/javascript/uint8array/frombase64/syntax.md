# Uint8Array.fromBase64(): Syntax

```js
Uint8Array.fromBase64(string)
Uint8Array.fromBase64(string, options)
```

### Parameters

- `string`
  - : A base64 string encoding bytes to convert to a `Uint8Array`. The string must only contain characters in the base64 alphabet, which includes A–Z, a–z, 0–9, and two special characters, which are either `+` and `/` (if using `alphabet: "base64"` in `options`) or `-` and `_` (if using `alphabet: "base64url"` in `options`). It may have padding `=` characters at the end. Any ASCII white space characters within the string are ignored.
- `options` (optional)
  - : An object customizing the base64 string interpretation process. It can contain the following properties:
    - `alphabet` (optional)
      - : A string specifying the base64 alphabet to use. It can be one of the following:
        - `"base64"` (default)
          - : Accept input encoded with the standard base64 alphabet, which uses `+` and `/`.
        - `"base64url"`
          - : Accept input encoded with the URL-safe base64 alphabet, which uses `-` and `_`.
    - `lastChunkHandling` (optional)
      - : A string specifying how to handle the last chunk of the base64 string. Because every 4 characters in base64 encodes 3 bytes, the string is separated into chunks of 4 characters. If the last chunk has fewer than 4 characters, it needs to be handled differently. It can be one of the following:
        - `"loose"` (default)
          - : The last chunk can either be 2 or 3 base64 characters, or exactly 4 characters long with padding `=` characters. The last chunk is decoded and appended to the result.
        - `"strict"`
          - : The last chunk must be exactly 4 characters long with padding `=` characters. Furthermore, [overflow bits](https://developer.mozilla.org/en-US/docs/Glossary/Base64#last_chunk) (trailing bits from the last base64 character that don't represent any data) must be 0. The last chunk is decoded and appended to the result.
        - `"stop-before-partial"`
          - : If the last chunk is exactly 4 characters long with padding `=` characters, then it's decoded and appended to the result. Otherwise, the last partial chunk is ignored (but if it contains one base64 character followed by `=`, then a syntax error is still thrown). This is useful if the string is coming from a stream and the last chunk is not yet complete. To know how many characters of the input were read, use `Uint8Array.prototype.setFromBase64()` instead (the linked page also contains an example of stream decoding using `"stop-before-partial"`).

### Return value

A new `Uint8Array` object containing the decoded bytes from the base64-encoded string.

### Exceptions

- `SyntaxError`
  - : Thrown if the input string contains characters outside the specified alphabet, or if the last chunk does not satisfy the `lastChunkHandling` option.
- `TypeError`
  - : Thrown in one of the following cases:
    - The input string is not a string.
    - The `options` object is not an object or `undefined`.
    - The options are not of the expected values or `undefined`.

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/JavaScript/Reference/Global_Objects/Uint8Array/fromBase64. Licence: CC BY-SA 2.5, code examples CC0.
