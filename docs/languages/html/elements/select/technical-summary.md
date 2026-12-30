# `<select>` HTML select element: Technical summary

<table class="properties">
  <tbody>
    <tr>
      <th scope="row">
        <a href="/en-US/docs/Web/HTML/Guides/Content_categories"
          >Content categories</a
        >
      </th>
      <td>
        <a href="/en-US/docs/Web/HTML/Guides/Content_categories#flow_content"
          >Flow content</a
        >,
        <a href="/en-US/docs/Web/HTML/Guides/Content_categories#phrasing_content"
          >phrasing content</a
        >,
        <a
          href="/en-US/docs/Web/HTML/Guides/Content_categories#interactive_content"
          >interactive content</a
        >,
        <a href="/en-US/docs/Web/HTML/Guides/Content_categories#listed"
          >listed</a
        >,
        <a href="/en-US/docs/Web/HTML/Guides/Content_categories#labelable"
          >labelable</a
        >,
        <a href="/en-US/docs/Web/HTML/Guides/Content_categories#resettable"
          >resettable</a
        >, and
        <a href="/en-US/docs/Web/HTML/Guides/Content_categories#submittable"
          >submittable</a
        >
        <a href="/en-US/docs/Web/HTML/Guides/Content_categories#form-associated_content"
          >form-associated</a
        > element
      </td>
    </tr>
    <tr>
      <th scope="row">Permitted content</th>
      <td>
        <ul>
          <li>`<option>`, `<optgroup>`, or `<hr>` elements, optionally preceded by a `<button>` element with a nested `<selectedcontent>` element if a dropdown box.</li>
          <li>`<div>`, `<script>`, `<template>`, and `<noscript>` elements.</li>
        </ul>
      </td>
    </tr>
    <tr>
      <th scope="row">Tag omission</th>
      <td>None, both the starting and ending tag are mandatory.</td>
    </tr>
    <tr>
      <th scope="row">Permitted parents</th>
      <td>
        Any element that accepts
        <a href="/en-US/docs/Web/HTML/Guides/Content_categories#phrasing_content"
          >phrasing content</a
        >.
      </td>
    </tr>
    <tr>
      <th scope="row">Implicit ARIA role</th>
      <td>
        <a href="/en-US/docs/Web/Accessibility/ARIA/Reference/Roles/combobox_role"><code>combobox</code></a> with <strong>no</strong>
        <code>multiple</code> attribute and <strong>no</strong>
        <code>size</code> attribute greater than 1, otherwise
        <a href="/en-US/docs/Web/Accessibility/ARIA/Reference/Roles/listbox_role"><code>listbox</code></a>.
      </td>
    </tr>
    <tr>
      <th scope="row">Permitted ARIA roles</th>
      <td>
        <a href="/en-US/docs/Web/Accessibility/ARIA/Reference/Roles/menu_role"><code>menu</code></a> with <strong>no</strong>
        <code>multiple</code> attribute and <strong>no</strong>
        <code>size</code> attribute greater than 1, otherwise <a href="/en-US/docs/Web/Accessibility/ARIA/Reference/Roles/combobox_role"><code>combobox</code></a>
        is permitted but not recommended.
      </td>
    </tr>
    <tr>
      <th scope="row">DOM interface</th>
      <td>`HTMLSelectElement`</td>
    </tr>
  </tbody>
</table>

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/HTML/Reference/Elements/select. Licence: CC BY-SA 2.5, code examples CC0.
