# RsaPssParams

The **`RsaPssParams`** dictionary of the [Web Crypto API](https://developer.mozilla.org/en-US/docs/Web/API/Web_Crypto_API) represents the object that should be passed as the `algorithm` parameter into `SubtleCrypto.sign()` or `SubtleCrypto.verify()`, when using the [RSA-PSS](https://developer.mozilla.org/en-US/docs/Web/API/SubtleCrypto/sign#rsa-pss) algorithm.

## Instance properties

- `name`
  - : A string. This should be set to `RSA-PSS`.
- `saltLength`
  - : A `long` integer representing the length of the random salt to use, in bytes.

    [RFC 3447](https://datatracker.ietf.org/doc/html/rfc3447) says that "Typical salt lengths" are either 0 or the length of the output of the [digest algorithm](https://developer.mozilla.org/en-US/docs/Web/API/SubtleCrypto#supported_algorithms) that was selected when this key was [generated](https://developer.mozilla.org/en-US/docs/Web/API/SubtleCrypto/generateKey). For example, if you use [SHA-256](https://developer.mozilla.org/en-US/docs/Web/API/SubtleCrypto/digest#supported_algorithms) as the digest algorithm, this could be 32.

    The maximum size of `saltLength` is given by:

    ```js
    Math.ceil((keySizeInBits - 1) / 8) - digestSizeInBytes - 2;
    ```

    So for a key length of 2048 bits and a digest output size of 32 bytes, the maximum size would be 222.

## Examples

See the examples for `SubtleCrypto.sign()` and `SubtleCrypto.verify()`.

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/API/RsaPssParams. Licence: CC BY-SA 2.5, code examples CC0.
