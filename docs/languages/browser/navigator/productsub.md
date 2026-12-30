# Navigator: productSub property

The **`Navigator.productSub`** read-only property that returns either the string "20030107", or the string "20100101".

## Value

Either "20030107", or "20100101".

## Examples

```js
document.body.textContent = `productSub: ${navigator.productSub}`;
```

## Notes

On IE, this property returns undefined.

On Apple Safari and Google Chrome this property always returns `20030107`.

On Firefox, this property always returns `20100101`.

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/API/Navigator/productSub. Licence: CC BY-SA 2.5, code examples CC0.
