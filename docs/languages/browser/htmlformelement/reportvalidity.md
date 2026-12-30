# HTMLFormElement: reportValidity() method

The **`reportValidity()`** method of the `HTMLFormElement` interface performs the same validity checking steps as the `checkValidity()` method. In addition, for each `invalid` event that was fired and not canceled, the browser displays the problem to the user.

## Syntax

```js
reportValidity()
```

### Parameters

None.

### Return value

Returns `true` if the associated controls' values have no validity problems; otherwise, returns `false`.

## Example

```js
document.forms["my-form"].addEventListener("submit", () => {
  document.forms["my-form"].reportValidity();
});
```

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/API/HTMLFormElement/reportValidity. Licence: CC BY-SA 2.5, code examples CC0.
