# `<tr>` HTML table row element: Examples

See `<table>` for a complete table example introducing common standards and best practices.

### Basic row setup

This example demonstrates a table with four rows and three columns, where the first column contains headers for the row data cells.

#### HTML

Four `<tr>` elements are used to create four table rows. Each row contains three cells - one header cell (`<th>`) and two data cells (`<td>`) - creating three columns. The [`scope`](https://developer.mozilla.org/en-US/docs/Web/HTML/Reference/Elements/th#scope) attribute set on each header cell specifies which cells they relate to, which in this example is all data cells within the `row`.

```html
<table>
  <tbody>
    <tr>
      <th scope="row">A</th>
      <td>Alfa</td>
      <td>AL fah</td>
    </tr>
    <tr>
      <th scope="row">B</th>
      <td>Bravo</td>
      <td>BRAH voh</td>
    </tr>
    <tr>
      <th scope="row">C</th>
      <td>Charlie</td>
      <td>CHAR lee</td>
    </tr>
    <tr>
      <th scope="row">D</th>
      <td>Delta</td>
      <td>DELL tah</td>
    </tr>
  </tbody>
</table>
```

#### CSS

The CSS `:nth-of-type` pseudo-class is used to select every `odd` row and set the `background-color` of those rows to a slightly darker tone, creating a so-called "zebra stripe" effect. This alternating background makes the rows of data in the table easier to parse and read—imagine having many rows and columns and trying to find some data in a particular row. In addition, the row header cells (`<th>` elements) are highlighted with a `background-color` to distinguish them from the data cells (`<td>` elements).

```css
tr:nth-of-type(odd) {
  background-color: #eeeeee;
}

tr th[scope="row"] {
  background-color: #d6ecd4;
}
```

```css
table {
  border-collapse: collapse;
  border: 2px solid rgb(140 140 140);
  font-family: sans-serif;
  font-size: 0.8rem;
  letter-spacing: 1px;
}

th,
td {
  border: 1px solid rgb(160 160 160);
  padding: 8px 10px;
}
```

#### Result

### Header row

This example extends the basic table from the [previous example](#basic_row_setup) by adding a header row as the first row of the table.

#### HTML

An additional table row (`<tr>`) is added as the first row of the table with column header cells (`<th>`) providing a header for each column. We put this row in a `<thead>` grouping element to indicate this is the header of the table. The [`scope`](https://developer.mozilla.org/en-US/docs/Web/HTML/Reference/Elements/th#scope) attribute is added to each header cell (`<th>`) within this head row to explicitly specify that each header cell relates to all the cells within its own column, even though those cells are in the `<tbody>`.

```html
<table>
  <thead>
    <tr>
      <th scope="col">Symbol</th>
      <th scope="col">Code word</th>
      <th scope="col">Pronunciation</th>
    </tr>
  </thead>
  <tbody>
    <tr>
      <th scope="row">A</th>
      <td>Alfa</td>
      <td>AL fah</td>
    </tr>
    <tr>
      <th scope="row">B</th>
      <td>Bravo</td>
      <td>BRAH voh</td>
    </tr>
    <tr>
      <th scope="row">C</th>
      <td>Charlie</td>
      <td>CHAR lee</td>
    </tr>
    <tr>
      <th scope="row">D</th>
      <td>Delta</td>
      <td>DELL tah</td>
    </tr>
  </tbody>
</table>
```

#### CSS

The CSS is nearly unchanged from the [previous example](#basic_row_setup), except for some additional styling to highlight the "header row" so that the headers of the columns stand out from the other cells.

```css
tr:nth-of-type(odd) {
  background-color: #eeeeee;
}

tr th[scope="col"] {
  background-color: #505050;
  color: white;
}

tr th[scope="row"] {
  background-color: #d6ecd4;
}
```

```css
table {
  border-collapse: collapse;
  border: 2px solid rgb(140 140 140);
  font-family: sans-serif;
  font-size: 0.8rem;
  letter-spacing: 1px;
}

th,
td {
  border: 1px solid rgb(160 160 160);
  padding: 8px 10px;
}
```

#### Result

### Sorting rows

There are no native methods for sorting the rows (`<tr>` elements) of a `<table>`. But using `Array.prototype.sort()`, `Node.removeChild`, and `Node.appendChild`, a custom `sort()` function can be implemented in JavaScript to sort an `HTMLCollection` of `<tr>` elements.

#### HTML

A `<tbody>` element is used in this basic table to mark the body section of the table and to include three rows (`<tr>` elements) with data (`<td>` elements), creating one column with numbers in descending order.

```html
<table>
  <tbody>
    <tr>
      <td>3</td>
    </tr>
    <tr>
      <td>2</td>
    </tr>
    <tr>
      <td>1</td>
    </tr>
  </tbody>
</table>
```

#### JavaScript

In the JavaScript code below, the created `sort()` function is attached to the `<tbody>` element so that it sorts the table cells in order of increasing value and updates the display accordingly.

```js
HTMLTableSectionElement.prototype.sort = function (cb) {
  Array.from(this.rows)
    .sort(cb)
    .forEach((e) => this.appendChild(this.removeChild(e)));
};

document
  .querySelector("table")
  .tBodies[0].sort((a, b) => a.textContent.localeCompare(b.textContent));
```

```css
table {
  border-collapse: collapse;
  border: 2px solid rgb(140 140 140);
  font-family: sans-serif;
  font-size: 0.8rem;
  letter-spacing: 1px;
}

td {
  border: 1px solid rgb(160 160 160);
  padding: 4px 8px;
}
```

#### Result

### Sorting rows with a click on header cells

This example extends the basic table from the [previous example](#sorting_rows) by making the sorting interactive and independent for multiple columns.

#### HTML

An additional data cell (`<td>` element) is added to each row (`<tr>` element) within the table body (`<tbody>` element) to create a second column with letters in ascending order. Using the `<thead>` element, a head section is added before the body section to introduce a head row with table header cells (`<th>` element). These header cells are used in the JavaScript code below to make them clickable and then to perform the corresponding sorting when activated per click.

```html
<table>
  <thead>
    <tr>
      <th>Numbers</th>
      <th>Letters</th>
    </tr>
  </thead>
  <tbody>
    <tr>
      <td>3</td>
      <td>A</td>
    </tr>
    <tr>
      <td>2</td>
      <td>B</td>
    </tr>
    <tr>
      <td>1</td>
      <td>C</td>
    </tr>
  </tbody>
</table>
```

#### JavaScript

A click event handler is added to each table header (`<th>` element) of each `<table>` in the `document`; it sorts all the rows (`<tr>` elements) of the `<tbody>` based on the contents of the data cells (`<td>` elements) contained in the rows.

> [!NOTE]
> This solution assumes that the `<td>` elements are populated by raw text with no descendant elements.

```js
const allTables = document.querySelectorAll("table");

for (const table of allTables) {
  const tBody = table.tBodies[0];
  const rows = Array.from(tBody.rows);
  const headerCells = table.tHead.rows[0].cells;

  for (const th of headerCells) {
    const cellIndex = th.cellIndex;

    th.addEventListener("click", () => {
      rows.sort((tr1, tr2) => {
        const tr1Text = tr1.cells[cellIndex].textContent;
        const tr2Text = tr2.cells[cellIndex].textContent;
        return tr1Text.localeCompare(tr2Text);
      });

      tBody.append(...rows);
    });
  }
}
```

```css
table {
  border-collapse: collapse;
  border: 2px solid rgb(140 140 140);
  font-family: sans-serif;
  font-size: 0.8rem;
  letter-spacing: 1px;
}

th,
td {
  border: 1px solid rgb(160 160 160);
  padding: 4px 8px;
}

th {
  background-color: #505050;
  color: white;
  cursor: pointer;
}
```

#### Result

> [!NOTE]
> To be usable and accessible, the header cell of each sortable column must be identifiable as a sorting button and each must define whether the column is currently sorted in ascending or descending order visually and with the [`aria-sort`](https://developer.mozilla.org/en-US/docs/Web/Accessibility/ARIA/Reference/Attributes/aria-sort) attribute. See the [ARIA Authoring Practices Guide](https://www.w3.org/WAI/ARIA/apg/)'s [sortable table example](https://www.w3.org/WAI/ARIA/apg/patterns/table/examples/sortable-table/) for more information.

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/HTML/Reference/Elements/tr. Licence: CC BY-SA 2.5, code examples CC0.
