# HTMLTableElement: Examples

### Using the DOM Table Interface

The `HTMLTableElement` interface provides some convenience methods for creating and manipulating tables. Two frequently used methods are `HTMLTableElement.insertRow` and `HTMLTableRowElement.insertCell`.

To add a row and some cells to an existing table:

```html
<table id="table0">
  <tbody>
    <tr>
      <td>Row 0 Cell 0</td>
      <td>Row 0 Cell 1</td>
    </tr>
  </tbody>
</table>
```

```js
const table = document.getElementById("table0");
const row = table.insertRow(-1);

for (let i = 0; i < 2; i++) {
  const cell = row.insertCell(-1);
  const text = `Row ${row.rowIndex} Cell ${i}`;
  cell.appendChild(document.createTextNode(text));
}
```

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/API/HTMLTableElement. Licence: CC BY-SA 2.5, code examples CC0.
