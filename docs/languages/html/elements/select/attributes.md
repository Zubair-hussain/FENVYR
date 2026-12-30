# `<select>` HTML select element: Attributes

This element includes the [global attributes](https://developer.mozilla.org/en-US/docs/Web/HTML/Reference/Global_attributes).

- [`autocomplete`](https://developer.mozilla.org/en-US/docs/Web/HTML/Reference/Attributes/autocomplete)
  - : A string providing a hint for a user agent's autocomplete feature. See [The HTML autocomplete attribute](https://developer.mozilla.org/en-US/docs/Web/HTML/Reference/Attributes/autocomplete) for a complete list of values and details on how to use autocomplete.
- `autofocus`
  - : This Boolean attribute lets you specify that a form control should have input focus when the page loads. Only one form element in a document can have the `autofocus` attribute.
- [`disabled`](https://developer.mozilla.org/en-US/docs/Web/HTML/Reference/Attributes/disabled)
  - : This Boolean attribute indicates that the user cannot interact with the control. If this attribute is not specified, the control inherits its setting from the containing element, for example `<fieldset>`; if there is no containing element with the `disabled` attribute set, then the control is enabled.
- [`form`](https://developer.mozilla.org/en-US/docs/Web/HTML/Reference/Attributes/form)
  - : The `<form>` element to associate the `<select>` with (its _form owner_). The value of this attribute must be the [`id`](https://developer.mozilla.org/en-US/docs/Web/HTML/Reference/Global_attributes/id) of a `<form>` in the same document. (If this attribute is not set, the `<select>` is associated with its ancestor `<form>` element, if any.)

    This attribute lets you associate `<select>` elements to `<form>`s anywhere in the document, not just inside a `<form>`. It can also override an ancestor `<form>` element.

- [`multiple`](https://developer.mozilla.org/en-US/docs/Web/HTML/Reference/Attributes/multiple)
  - : This Boolean attribute indicates that zero or more options can be selected in the list. If it is not specified, then only one option can be selected at a time. Multiple selected options are submitted using the `URLSearchParams` array convention, i.e., `name=value1&name=value2`. If `multiple` is specified, `size` defaults to `4` instead of `1`.
- `name`
  - : This attribute is used to specify the name of the control.
- [`required`](https://developer.mozilla.org/en-US/docs/Web/HTML/Reference/Attributes/required)
  - : This Boolean attribute indicates that the user must select at least one option before the form can be submitted. The `<select>` has no selected options if it has no options, `multiple` is specified and the user deselects all options, the select's value is programmatically set to `""`, or only the _placeholder label option_ is selected. Any option other than the placeholder label option is considered valid, even if its value is also empty.

    The placeholder label option is the text shown in the box before the user makes a choice, like the "--Please choose an option--" in the [Try it](#try_it) demo above. Semantically, it is considered equivalent to the [`placeholder`](https://developer.mozilla.org/en-US/docs/Web/HTML/Reference/Attributes/placeholder) attribute and is not considered an actual option. It is defined as the first option in the options list which is a direct child of the `<select>` (not inside an `<optgroup>`) and has an empty string as its value. It is only relevant when the `size` is `1` and `multiple` is not specified; in all other cases, such an `<option>` is just a regular option due to the way the `<select>` is rendered.

- [`size`](https://developer.mozilla.org/en-US/docs/Web/HTML/Reference/Attributes/size)
  - : Specifies the number of options to display in the closed state as a positive integer. If the attribute is not specified, the default value is `1`, unless the `multiple` attribute is specified, in which case the default value is `4`. If the value is greater than `1` or the `multiple` attribute is present, browsers render a scrolling list box that has the specified number of rows visible; otherwise the options render as a drop-down list. For backwards compatibility, the `size` property always returns `0` as the default value.

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/HTML/Reference/Elements/select. Licence: CC BY-SA 2.5, code examples CC0.
