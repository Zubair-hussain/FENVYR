# `dir` HTML global attribute: Values

It can have the following values:

- `ltr`, which sets a _left-to-right_ base direction;
- `rtl`, which sets a _right-to-left_ base direction;
- `auto`, which lets the user agent determine the base direction from the text, generally using the first character with a strong directionality (skipping `<bdi>`, `<script>`, `<style>`, `<textarea>`, and elements with valid `dir` attributes). For `<textarea>` and `<pre>`, the rendering direction is determined separately for each paragraph of text.

> [!NOTE]
> The `auto` value should be used for data with an unknown directionality, like data coming from user input or external data.
>
> If the [`dirname`](https://developer.mozilla.org/en-US/docs/Web/HTML/Reference/Attributes/dirname) attribute is used when users submit input, it may be possible to render the data with a specified directionality instead of relying on automatic detection.

If unspecified or invalid, the direction is generally [inherited](#inheritance) from the parent element. Omitting `dir` does not enable automatic direction detection.

### Inheritance

If an element has no `dir` attribute, it generally inherits the direction of its [parent element](https://developer.mozilla.org/en-US/docs/Web/API/Node/parentElement), or the `host` if the parent node is a `ShadowRoot`. If no ancestor sets a direction, the default is left-to-right.

There are exceptions:

- A `<bdi>` element determines its direction from its content, as if `dir="auto"` were set.
- An [`<input type="tel">`](https://developer.mozilla.org/en-US/docs/Web/HTML/Reference/Elements/input/tel) element uses left-to-right direction.

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/HTML/Reference/Global_attributes/dir. Licence: CC BY-SA 2.5, code examples CC0.
