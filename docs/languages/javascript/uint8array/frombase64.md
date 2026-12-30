# Uint8Array.fromBase64()

The **`Uint8Array.fromBase64()`** static method creates a new `Uint8Array` object from a [base64](https://developer.mozilla.org/en-US/docs/Glossary/Base64)-encoded string.

This method should be preferred over `Window.atob()` because it results in a byte array, which is easier to work with than a string containing raw bytes, unless your decoded binary data is actually intended to be ASCII text. If you already have an array buffer allocated and you want to populate it, use the instance method `Uint8Array.prototype.setFromBase64()` instead.

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/JavaScript/Reference/Global_Objects/Uint8Array/fromBase64. Licence: CC BY-SA 2.5, code examples CC0.
