# `<body>` HTML document body element: Technical summary

<table class="properties">
  <tbody>
    <tr>
      <th scope="row">
        <a href="/en-US/docs/Web/HTML/Guides/Content_categories"
          >Content categories</a
        >
      </th>
      <td>
        None.
      </td>
    </tr>
    <tr>
      <th scope="row">Permitted content</th>
      <td>
        <a href="/en-US/docs/Web/HTML/Guides/Content_categories#flow_content"
          >Flow content</a
        >.
      </td>
    </tr>
    <tr>
      <th scope="row">Tag omission</th>
      <td>
        The start tag may be omitted if the element is empty, or if the first
        thing inside it is not ASCII whitespace or a comment, except if the
        first thing inside it is a `<meta>`,
        `<noscript>`, `<link>`,
        `<script>`, `<style>`, or
        `<template>` element. The end tag may be omitted if the
        <code>&#x3C;body></code> element is not immediately followed by a
        comment.
      </td>
    </tr>
    <tr>
      <th scope="row">Permitted parents</th>
      <td>
        It must be the second element of an `<html>`
        element.
      </td>
    </tr>
    <tr>
      <th scope="row">Implicit ARIA role</th>
      <td>
        <code
          ><a href="/en-US/docs/Web/Accessibility/ARIA/Reference/Roles/generic_role"
            >generic</a
          ></code
        >
      </td>
    </tr>
    <tr>
      <th scope="row">Permitted ARIA roles</th>
      <td>No <code>role</code> permitted</td>
    </tr>
    <tr>
      <th scope="row">DOM interface</th>
      <td>
        `HTMLBodyElement`
        <ul>
          <li>
            The <code>&#x3C;body></code> element exposes the
            `HTMLBodyElement` interface.
          </li>
          <li>
            You can access the <code>&#x3C;body></code> element through the
            `document.body` property.
          </li>
        </ul>
      </td>
    </tr>
  </tbody>
</table>

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/HTML/Reference/Elements/body. Licence: CC BY-SA 2.5, code examples CC0.
