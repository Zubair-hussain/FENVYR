# `<select>` HTML select element: Usage notes

Typically, like other form controls, a `<select>` element is associated with a `<label>` for accessibility purposes, as well as a `name` attribute to represent the name of the associated data point submitted to the server. Each menu option is defined by an `<option>` element nested inside the `<select>`.

Each `<option>` element should have a [`value`](https://developer.mozilla.org/en-US/docs/Web/HTML/Reference/Elements/option#value) attribute containing the data value to submit to the server when that option is selected. If no `value` attribute is included, the value defaults to the text contained inside the element. You can include a [`selected`](https://developer.mozilla.org/en-US/docs/Web/HTML/Reference/Elements/option#selected) attribute on an `<option>` element to make it selected by default when the page first loads. If no `selected` attribute is specified, the first `<option>` element will be selected by default.

A `<select>` element is represented in JavaScript by an `HTMLSelectElement` object, and this object has a `value` property which contains the value of the selected `<option>`.

You can further nest `<option>` elements inside `<optgroup>` elements to create separate groups of options inside the dropdown. You can also include `<hr>` elements to create separators that add visual breaks between options.

For further examples, see [The native form widgets: Drop-down content](https://developer.mozilla.org/en-US/docs/Learn_web_development/Extensions/Forms/Other_form_controls#drop-down_controls).

### Options inside wrapper elements

The `<select>` element builds its list of options from all `<option>` descendants, not just its direct children.
This means that options can be wrapped in other elements, such as `<div>` elements, and they will still appear as selectable options in the dropdown and be included in form submission.
Wrapper elements are useful for styling in [customizable select elements](https://developer.mozilla.org/en-US/docs/Learn_web_development/Extensions/Forms/Customizable_select) but have no effect on the select's behavior: they don't create groups, labels, or separators.
To group options under a heading, use an `<optgroup>`; an `<option>` counts as part of an `<optgroup>` if the group is an ancestor, so wrapper elements may also be used inside a group without breaking the association.

> [!NOTE]
> Browsers with modern parsing behavior preserve all elements written inside a `<select>` in the DOM — including wrapper elements, `<button>`, and `<selectedcontent>`.
> Older browsers instead remove non-permitted elements while parsing, keeping only the `<option>`, `<optgroup>`, and `<hr>` structure.
> As a result, styling, markup, or scripting that depends on the removed elements will not work on older browsers.

### Selecting multiple options

A `<select>` element with the [`multiple`](https://developer.mozilla.org/en-US/docs/Web/HTML/Reference/Attributes/multiple) attribute lets the user choose zero or more options. How the control is rendered depends on the [`size`](#size) attribute:

- If the `multiple` attribute is set, browsers show a scrolling list box, unless the `size` is set to `1`. When `size` is omitted, the list box is four options tall, even if there are fewer options.
- If `size` is `1`, supporting browsers display a drop-down that lets the user select more than one option when the control is active. If exactly one option is selected, the selected option is displayed, otherwise, the control displays the count of its selected options as a single-line list box. Browsers that don't support these features display a multiple option menu list within a control that is the height of a single-line box.

When using the `multiple` attribute, always inform users that more than one option can be selected.

The following example uses `<select multiple size="1">` to create a drop-down that allows multiple selections:

```html
<label for="flavors">Choose one or more ice cream flavors:</label>
<select id="flavors" name="flavors" multiple size="1">
  <option value="chocolate">Chocolate</option>
  <option value="strawberry">Strawberry</option>
  <option value="vanilla">Vanilla</option>
</select>
```

#### Selecting options in a list box

On a desktop computer, there are a number of ways to select multiple options in a `<select>` element with a `multiple` attribute and a `size` attribute greater than `1`.

Mouse users can hold the <kbd>Ctrl</kbd> (<kbd>Command</kbd> on macOS) or <kbd>Shift</kbd> key (depending on what makes sense for your operating system) and then click multiple options to select/deselect them.

> [!NOTE]
> The keyboard mechanisms described below are not standardized and depend on the browser and operating system.
>
> For example, Firefox on macOS additionally supports using <kbd>Ctrl</kbd>, while Safari on macOS does not support using <kbd>Space</kbd> for non-contiguous selection.

Keyboard users can select multiple contiguous items by:

- Focusing on the `<select>` element (e.g., using <kbd>Tab</kbd>).
- Selecting an item at the top or bottom of the range they want to select using the <kbd>Up</kbd> and <kbd>Down</kbd> cursor keys to go up and down the options.
- Holding down the <kbd>Shift</kbd> key and then using the <kbd>Up</kbd> and <kbd>Down</kbd> cursor keys to increase or decrease the range of items selected.

Keyboard users can select multiple non-contiguous items by:

- Focusing on the `<select>` element (e.g., using <kbd>Tab</kbd>).
- Holding down the <kbd>Ctrl</kbd> key (<kbd>Command</kbd> on macOS) then using the <kbd>Up</kbd> and <kbd>Down</kbd> cursor keys to change the "focused" select option, i.e., the one that will be selected if you choose to do so. The "focused" select option is highlighted with a dotted outline, in the same way as a keyboard-focused link.
- Pressing <kbd>Space</kbd> to select/deselect "focused" select options.

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/HTML/Reference/Elements/select. Licence: CC BY-SA 2.5, code examples CC0.
