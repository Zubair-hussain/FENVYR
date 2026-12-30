# HTMLFormElement: method property

The **`HTMLFormElement.method`** property represents the
HTTP method used to submit the `<form>`.

Unless explicitly specified, the default method is 'get'.

## Value

A string.

## Examples

```js
document.forms["my-form"].method = "post";

const formElement = document.createElement("form"); // Create a form
document.body.appendChild(formElement);
console.log(formElement.method); // 'get'
```

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/API/HTMLFormElement/method. Licence: CC BY-SA 2.5, code examples CC0.
