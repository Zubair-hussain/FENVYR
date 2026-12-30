# `field-sizing` CSS property: Description

`field-sizing: content` overrides the default preferred sizing of form elements. This setting provides a way to configure text inputs to shrinkwrap their content and grow as more text is entered. They stop expanding when they reach maximum size limits (defined by the size of their containing element or set via CSS), at which point scrolling is required to view all the content.

### Elements affected by `field-sizing: content`

Specifically, `field-sizing` to `content` affects the following elements:

- Form input types that accept direct text input from users. This includes [`email`](https://developer.mozilla.org/en-US/docs/Web/HTML/Reference/Elements/input/email), [`number`](https://developer.mozilla.org/en-US/docs/Web/HTML/Reference/Elements/input/number), [`password`](https://developer.mozilla.org/en-US/docs/Web/HTML/Reference/Elements/input/password), [`search`](https://developer.mozilla.org/en-US/docs/Web/HTML/Reference/Elements/input/search), [`tel`](https://developer.mozilla.org/en-US/docs/Web/HTML/Reference/Elements/input/tel), [`text`](https://developer.mozilla.org/en-US/docs/Web/HTML/Reference/Elements/input/text), and [`url`](https://developer.mozilla.org/en-US/docs/Web/HTML/Reference/Elements/input/url) types.
  - If no minimum width is set on the control, it will only be as wide as the text cursor.
  - Controls with [`placeholder`](https://developer.mozilla.org/en-US/docs/Web/HTML/Reference/Elements/input#placeholder) attributes will be rendered large enough to display the placeholder text.
  - The [`size`](https://developer.mozilla.org/en-US/docs/Web/HTML/Reference/Elements/input#size) attribute modifies the default preferred size of such `<input>` elements. As a result, `size` has no effect on `<input>` elements with `field-sizing: content` set.
- [`file`](https://developer.mozilla.org/en-US/docs/Web/HTML/Reference/Elements/input/file) inputs. Direct text input is not possible; however, the displayed filename changes as the user selects a new file to upload. When `field-sizing: content` is set, the control will change size to shrinkwrap the filename.
- `<textarea>` controls. It is worth noting that `<textarea>` elements with `field-sizing: content` set behave much like single-line text controls, with the following additions:
  - If `<textarea>` elements are unable to grow due to a width constraint, they will start to grow in height to display additional rows of content. When a height constraint is then reached, they will then start to show a scrollbar to allow all the content to be viewed.
  - [`rows`](https://developer.mozilla.org/en-US/docs/Web/HTML/Reference/Elements/textarea#rows) and [`cols`](https://developer.mozilla.org/en-US/docs/Web/HTML/Reference/Elements/textarea#cols) attributes modify the default preferred size of a `<textarea>`. As a result, `rows`/`cols` have no effect on `<textarea>` elements with `field-sizing: content` set.
- `<select>` controls. These behave a bit differently to what you might expect with `field-sizing: content` set. The effect depends on the type of `<select>` control you are creating:
  - Regular drop-down boxes will change their width to always fit the displayed option value as new values are selected. (By default, the drop-down's size is set to be large enough to display the longest option value.)
  - List boxes (`<select>` elements with the [`multiple`](https://developer.mozilla.org/en-US/docs/Web/HTML/Reference/Elements/select#multiple) or [`size`](https://developer.mozilla.org/en-US/docs/Web/HTML/Reference/Elements/select#size) attribute) will be large enough to display all the options without needing to scroll. (By default, the drop-down box will require scrolling to view all the option values.)
  - The [`size`](https://developer.mozilla.org/en-US/docs/Web/HTML/Reference/Elements/select#size) attribute has very little effect on `<select>` elements that have `field-sizing: content` set. In such cases, the browser checks if the `size` is equal to `1` to determine whether the `<select>` control should appear as a drop-down or a listbox. However, it will always display all the options of a listbox, even if `size` is smaller than the number of options.

### `field-sizing` interaction with other size settings

The sizing flexibility provided to form controls by `field-sizing: content` can be overridden if you use other CSS sizing properties. Avoid setting a fixed `width` and `height` when using `field-sizing: content` because they will reimpose a fixed size on the control. However, using properties like `min-width` and `max-width` alongside `field-sizing: content` is quite effective because they allow the control to grow and shrink with the entered text and also prevent the control from becoming too large or too small.

The [`maxlength`](https://developer.mozilla.org/en-US/docs/Web/HTML/Reference/Elements/input#maxlength) attribute causes the control to stop growing in size when the maximum character limit is reached.

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/CSS/Reference/Properties/field-sizing. Licence: CC BY-SA 2.5, code examples CC0.
