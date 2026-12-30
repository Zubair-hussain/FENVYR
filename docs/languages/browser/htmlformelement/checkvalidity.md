# HTMLFormElement: checkValidity() method

The **`checkValidity()`** method of the `HTMLFormElement` interface returns a boolean value which indicates if all associated controls meet any [constraint validation](https://developer.mozilla.org/en-US/docs/Web/HTML/Guides/Constraint_validation) rules applied to them. The method also fires an `invalid` event on each invalid element, but not on the form element itself. Because there's no default browser behavior for `checkValidity()`, canceling this `invalid` event has no effect.

> [!NOTE]
> The `:valid` and `:invalid` CSS pseudo-classes are applied to `<form>` elements based on the validity of its owned form controls, not the validity of the `<form>` element itself.

## Syntax

```js
checkValidity()
```

### Parameters

None.

### Return value

Returns `true` if the associated controls' values have no validity problems; otherwise, returns `false`.

## Examples

In the following example, calling `checkValidity()` would return `true` or `false`.

```js
const element = document.getElementById("myForm");
console.log(element.checkValidity());
```

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/API/HTMLFormElement/checkValidity. Licence: CC BY-SA 2.5, code examples CC0.
