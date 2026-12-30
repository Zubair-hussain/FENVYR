# Element: lastElementChild property

The **`Element.lastElementChild`** read-only property
returns an element's last child `Element`, or `null` if there
are no child elements.

`Element.lastElementChild` includes only element nodes.
To get all child nodes, including non-element nodes like text and comment nodes, use `Node.lastChild`.

## Value

An `Element` object, or `null`.

## Examples

```html
<ul id="list">
  <li>First (1)</li>
  <li>Second (2)</li>
  <li>Third (3)</li>
</ul>
```

```js
const list = document.getElementById("list");
console.log(list.lastElementChild.textContent);
// logs "Third (3)"
```

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/API/Element/lastElementChild. Licence: CC BY-SA 2.5, code examples CC0.
