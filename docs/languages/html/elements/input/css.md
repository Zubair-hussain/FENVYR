# `<input>` HTML input element: CSS

Inputs, being replaced elements, have a few features not applicable to non form elements. There are CSS selectors that can specifically target form controls based on their UI features, also known as UI pseudo-classes. The input element can also be targeted by type with attribute selectors. There are some properties that are especially useful as well.

### UI pseudo-classes

<table class="no-markdown">
  <caption>
    Pseudo-classes relevant to the
    <code>&#x3C;input></code>
    element:
  </caption>
  <thead>
    <tr>
      <th>Pseudo-class</th>
      <th>Description</th>
    </tr>
  </thead>
  <tbody>
    <tr>
      <td>`:enabled`</td>
      <td>
        Any currently enabled element that can be activated (selected, clicked
        on, typed into, etc.) or accept focus and also has a disabled state, in
        which it can't be activated or accept focus.
      </td>
    </tr>
    <tr>
      <td>`:disabled`</td>
      <td>
        Any currently disabled element that has an enabled state, meaning it
        otherwise could be activated (selected, clicked on, typed into, etc.) or
        accept focus were it not disabled.
      </td>
    </tr>
    <tr>
      <td>`:read-only`</td>
      <td>Element not editable by the user</td>
    </tr>
    <tr>
      <td>`:read-write`</td>
      <td>Element that is editable by the user.</td>
    </tr>
    <tr>
      <td>`:placeholder-shown`</td>
      <td>
        Element that is currently displaying <a href="#placeholder"><code>placeholder</code> text</a>,
        including <code>&#x3C;input></code> and `<textarea>` elements with the <a href="#placeholder"><code>placeholder</code></a> attribute present that has, as yet, no value.
      </td>
    </tr>
    <tr>
      <td>`:default`</td>
      <td>
        Form elements that are the default in a group of related elements.
        Matches `<checkbox>` and
        `<radio>` input types that
        were checked on page load or render.
      </td>
    </tr>
    <tr>
      <td>`:checked`</td>
      <td>
        Matches `<checkbox>` and
        `<radio>` input types that
        are currently checked (and the `<option>` in a
        `<select>` that is currently selected).
      </td>
    </tr>
    <tr>
      <td>`:indeterminate`</td>
      <td>
        `<checkbox>` elements
        whose indeterminate property is set to true by JavaScript,
        `<radio>` elements, when all
        radio buttons with the same name value in the form are unchecked, and
        `<progress>` elements in an indeterminate state
      </td>
    </tr>
    <tr>
      <td>`:valid`</td>
      <td>
        Form controls that can have constraint validation applied and are
        currently valid.
      </td>
    </tr>
    <tr>
      <td>`:invalid`</td>
      <td>
        Form controls that have constraint validation applied and are currently
        not valid. Matches a form control whose value doesn't match the
        constraints set on it by its attributes, such as
        <a href="#required"><code>required</code></a>,
        <a href="#pattern"><code>pattern</code></a>,
        <a href="#step"><code>step</code></a> and <a href="#max"><code>max</code></a>.
      </td>
    </tr>
    <tr>
      <td>`:in-range`</td>
      <td>
        A non-empty input whose current value is within the range limits
        specified by the <a href="#min"><code>min</code></a> and <a href="#max"><code>max</code></a> attributes and the <a href="#step"><code>step</code></a>.
      </td>
    </tr>
    <tr>
      <td>`:out-of-range`</td>
      <td>
        A non-empty input whose current value is NOT within the range limits
        specified by the <a href="#min"><code>min</code></a>
        and <a href="#max"><code>max</code></a> attributes or
        does not adhere to the <a href="#step"><code>step</code></a> constraint.
      </td>
    </tr>
    <tr>
      <td>`:required`</td>
      <td>
        <code>&#x3C;input></code>, `<select>`, or `<textarea>` element that has the <a href="#required"><code>required</code></a> attribute set on it.
        Only matches elements that can be required.
        The attribute included on a non-requirable element will not make for a match.
      </td>
    </tr>
    <tr>
      <td>`:optional`</td>
      <td>
        <code>&#x3C;input></code>, `<select>`, or
        `<textarea>` element that does NOT have the <a href="#required"><code>required</code></a> attribute set on it.
        Does not match elements that can't be required.
      </td>
    </tr>
    <tr>
      <td>`:blank`</td>
      <td>
        <code>&#x3C;input></code> and `<textarea>` elements that currently have no value.
      </td>
    </tr>
    <tr>
      <td>`:user-invalid`</td>
      <td>
        Similar to <code>:invalid</code>, but is activated on blur. Matches
        invalid input but only after the user interaction, such as by focusing
        on the control, leaving the control, or attempting to submit the form
        containing the invalid control.
      </td>
    </tr>
    <tr>
      <td>`:open`</td>
      <td>
        <code>&lt;input&gt;</code> elements that display a picker for the user to choose a value from (for example <a href="/en-US/docs/Web/HTML/Reference/Elements/input/color"><code>&lt;input type="color"&gt;</code></a>) — but only when the element is in the open state, that is, when the picker is displayed.
      </td>
    </tr>
  </tbody>
</table>

#### Pseudo-classes example

We can style a checkbox label based on whether the checkbox is checked or not. In this example, we are styling the `color` and `font-weight` of the `<label>` that comes immediately after a checked input. We haven't applied any styles if the `input` is not checked.

```html
<input id="checkboxInput" type="checkbox" />
<label for="checkboxInput">Toggle the checkbox on and off</label>
```

```css
input:checked + label {
  color: red;
  font-weight: bold;
}
```

### Attribute selectors

It is possible to target different types of form controls based on their [`type`](#type) using [attribute selectors](https://developer.mozilla.org/en-US/docs/Learn_web_development/Core/Styling_basics/Attribute_selectors). CSS attribute selectors match elements based on either just the presence of an attribute or the value of a given attribute.

```css
/* matches a password input */
input[type="password"] {
}

/* matches a form control whose valid values are limited to a range of values */
input[min][max] {
}

/* matches a form control with a pattern attribute */
input[pattern] {
}
```

### ::placeholder

By default, the appearance of placeholder text is a translucent or light gray. The `::placeholder` pseudo-element is the input's [`placeholder` text](#placeholder). It can be styled with a limited subset of CSS properties.

```css
::placeholder {
  color: blue;
}
```

Only the subset of CSS properties that apply to the `::first-line` pseudo-element can be used in a rule using `::placeholder` in its selector.

### caret-color

A property specific to text entry-related elements is the CSS `caret-color` property, which lets you set the color used to draw the text input caret:

#### HTML

```html
<label for="textInput">Note the red caret:</label>
<input id="textInput" class="custom" size="32" />
```

#### CSS

```css
input.custom {
  caret-color: red;
  font:
    16px "Helvetica",
    "Arial",
    sans-serif;
}
```

#### Result

### field-sizing

The `field-sizing` property enables you to control the sizing behavior of form inputs (i.e., they are given a default preferred size by default.) This property enables you to override the default behavior, allowing form controls to adjust in size to fit their contents.

This property is typically used to create form fields that shrinkwrap their content and grow as more text is entered. This works with input types that accept direct text input (for example, [`text`](https://developer.mozilla.org/en-US/docs/Web/HTML/Reference/Elements/input/text) and [`url`](https://developer.mozilla.org/en-US/docs/Web/HTML/Reference/Elements/input/url)), input type [`file`](https://developer.mozilla.org/en-US/docs/Web/HTML/Reference/Elements/input/file), and `<textarea>` elements.

### object-position and object-fit

In certain cases (typically involving non-textual inputs and specialized interfaces), the `<input>` element is a replaced element. When it is, the position and size of the element's size and positioning within its frame can be adjusted using the CSS `object-position` and `object-fit` properties.

### Styling

For more information about adding color to elements in HTML, see:

- [Applying color to HTML elements using CSS](https://developer.mozilla.org/en-US/docs/Web/CSS/Guides/Colors/Applying_color).

Also see:

- [Styling HTML forms](https://developer.mozilla.org/en-US/docs/Learn_web_development/Extensions/Forms/Styling_web_forms)
- [Advanced styling for HTML forms](https://developer.mozilla.org/en-US/docs/Learn_web_development/Extensions/Forms/Advanced_form_styling) and

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/HTML/Reference/Elements/input. Licence: CC BY-SA 2.5, code examples CC0.
