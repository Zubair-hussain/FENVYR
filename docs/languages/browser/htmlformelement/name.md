# HTMLFormElement: name property

The **`HTMLFormElement.name`** property represents the name of
the current `<form>` element as a string.

If your `<Form>` element contains an element named _name_ then
that element overrides the `form.name` property, so that you can't access it.

## Value

A string.

## Examples

```js
const form1name = document.getElementById("form1").name;

if (form1name !== document.form.form1) {
  // Browser doesn't support this form of reference
}
```

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/API/HTMLFormElement/name. Licence: CC BY-SA 2.5, code examples CC0.
