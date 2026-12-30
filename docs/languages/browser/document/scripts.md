# Document: scripts property

The **`scripts`** read-only property of the `Document` interface returns a list of the `<script>` elements in the document. The returned object is an `HTMLCollection`.

## Value

An `HTMLCollection`. You can use this just like an array to get all the
elements in the list.

## Examples

This example looks to see if the page has any `<script>` elements.

```js
let scripts = document.scripts;

if (scripts.length) {
  alert("This page has scripts!");
}
```

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/API/Document/scripts. Licence: CC BY-SA 2.5, code examples CC0.
