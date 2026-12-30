# `<param>` HTML object parameter element

The **`<param>`** [HTML](https://developer.mozilla.org/en-US/docs/Web/HTML) element defines parameters for an `<object>` element.

> [!NOTE]
> Use the `<object>` element with a [`data`](https://developer.mozilla.org/en-US/docs/Web/HTML/Reference/Elements/object#data) attribute to set the URL of an external resource.

## Attributes

This element includes the [global attributes](https://developer.mozilla.org/en-US/docs/Web/HTML/Reference/Global_attributes).

- `name` (deprecated) (not standard)
  - : Name of the parameter.
- `value` (deprecated) (not standard)
  - : Specifies the value of the parameter.
- `type` (deprecated) (not standard)
  - : Only used if the `valuetype` is set to `ref`. Specifies the MIME type of values found at the URI specified by value.
- `valuetype` (deprecated) (not standard)
  - : Specifies the type of the `value` attribute. Possible values are:
    - `data`: Default value. The value is passed to the object's implementation as a string.
    - `ref`: The value is a URI to a resource where run-time values are stored.
    - `object`: An ID of another `<object>` in the same document.

## Technical summary

<table class="properties">
  <tbody>
    <tr>
      <th scope="row">
        <a href="/en-US/docs/Web/HTML/Guides/Content_categories"
          >Content categories</a
        >
      </th>
      <td>None.</td>
    </tr>
    <tr>
      <th scope="row">Permitted content</th>
      <td>None; it is a void element.</td>
    </tr>
    <tr>
      <th scope="row">Tag omission</th>
      <td>Must have a start tag and must not have an end tag.</td>
    </tr>
    <tr>
      <th scope="row">Permitted parents</th>
      <td>
        An `<object>` before any
        <a href="/en-US/docs/Web/HTML/Guides/Content_categories#flow_content"
          >flow content</a
        >.
      </td>
    </tr>
    <tr>
      <th scope="row">Implicit ARIA role</th>
      <td>
        <a href="https://w3c.github.io/html-aria/#dfn-no-corresponding-role"
          >No corresponding role</a
        >
      </td>
    </tr>
    <tr>
      <th scope="row">Permitted ARIA roles</th>
      <td>No <code>role</code> permitted</td>
    </tr>
    <tr>
      <th scope="row">DOM interface</th>
      <td>`HTMLParamElement`</td>
    </tr>
  </tbody>
</table>

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/HTML/Reference/Elements/param. Licence: CC BY-SA 2.5, code examples CC0.
