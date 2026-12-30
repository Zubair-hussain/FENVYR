# HTMLFormElement: reset() method

The **`HTMLFormElement.reset()`** method restores a form
element's default values. This method does the same thing as clicking the form's
[`<input type="reset">`](https://developer.mozilla.org/en-US/docs/Web/HTML/Reference/Elements/input/reset) control.

If a form control (such as a reset button) has a name or id of _reset_ it will
mask the form's reset method. It does not reset other attributes in the input, such as
`disabled`.

Note that if `setAttribute()` is called to set
the value of a particular attribute, a subsequent call to `reset()` won't
reset the attribute to its default value, but instead will keep the attribute at
whatever value the `setAttribute()` call set it to.

## Syntax

```js
reset()
```

### Parameters

None.

### Return value

None (`undefined`).

## Examples

```js
document.getElementById("my-form").reset();
```

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/API/HTMLFormElement/reset. Licence: CC BY-SA 2.5, code examples CC0.
