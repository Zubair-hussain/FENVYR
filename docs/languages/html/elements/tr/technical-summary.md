# `<tr>` HTML table row element: Technical summary

<table class="properties">
  <tbody>
    <tr>
      <th scope="row">
        <a href="/en-US/docs/Web/HTML/Guides/Content_categories"
          >Content categories</a
        >
      </th>
      <td>None</td>
    </tr>
    <tr>
      <th scope="row">Permitted content</th>
      <td>
        Zero or more `<td>` and/or
        `<th>` elements;
        script-supporting elements
        (`<script>` and
        `<template>`) are also allowed.
      </td>
    </tr>
    <tr>
      <th scope="row">Tag omission</th>
      <td>
        Start tag is mandatory. End tag may be omitted if the
        <code>&lt;tr&gt;</code> element is immediately followed by a
        <code>&lt;tr&gt;</code> element, or if the row is the last element
        in its parent table group (`<thead>`,
        `<tbody>` or `<tfoot>`)
        element.
      </td>
    </tr>
    <tr>
      <th scope="row">Permitted parents</th>
      <td>
        `<table>` (only if the table has no child
        `<tbody>` element, and even then only after any
        `<caption>`,
        `<colgroup>`, and
        `<thead>` elements); otherwise, the parent must
        be a `<thead>`, `<tbody>` or
        `<tfoot>` element.
      </td>
    </tr>
    <tr>
      <th scope="row">Implicit ARIA role</th>
      <td>
        <code
          ><a href="/en-US/docs/Web/Accessibility/ARIA/Reference/Roles/row_role"
            >row</a
          ></code
        >
      </td>
    </tr>
    <tr>
      <th scope="row">Permitted ARIA roles</th>
      <td>Any</td>
    </tr>
    <tr>
      <th scope="row">DOM interface</th>
      <td>`HTMLTableRowElement`</td>
    </tr>
  </tbody>
</table>

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/HTML/Reference/Elements/tr. Licence: CC BY-SA 2.5, code examples CC0.
