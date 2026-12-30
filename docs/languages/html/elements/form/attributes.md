# `<form>` HTML form element: Attributes

This element includes the [global attributes](https://developer.mozilla.org/en-US/docs/Web/HTML/Reference/Global_attributes).

- `accept` (deprecated)
  - : Comma-separated [content types](https://developer.mozilla.org/en-US/docs/Web/SVG/Guides/Content_type) the server accepts.

    > [!NOTE]
    > **This attribute has been deprecated and should not be used.** Instead, use the [`accept`](https://developer.mozilla.org/en-US/docs/Web/HTML/Reference/Elements/input#accept) attribute on `<input type=file>` elements.

- `accept-charset`
  - : The character encoding accepted by the server.
    The specification allows a single case-insensitive value of `"UTF-8"`, reflecting the ubiquity of this encoding (historically multiple character encodings could be specified as a comma-separated or space-separated list).

- `autocapitalize`
  - : Controls whether inputted text is automatically capitalized and, if so, in what manner. See the [`autocapitalize`](https://developer.mozilla.org/en-US/docs/Web/HTML/Reference/Global_attributes/autocapitalize) global attribute page for more information.

- [`autocomplete`](https://developer.mozilla.org/en-US/docs/Web/HTML/Reference/Attributes/autocomplete)
  - : Indicates whether input elements can by default have their values automatically completed by the browser. `autocomplete` attributes on form elements override it on `<form>`. Possible values:
    - `off`: The browser may not automatically complete entries. (Browsers tend to ignore this for suspected login forms; see [Managing autofill for login fields](https://developer.mozilla.org/en-US/docs/Web/Security/Practical_implementation_guides/Turning_off_form_autocompletion#managing_autofill_for_login_fields).)
    - `on`: The browser may automatically complete entries.

- `name`
  - : The name of the form. The value must not be the empty string, and must be unique among the `form` elements in the forms collection that it is in, if any. The name becomes a property of the `Window`, `Document`, and `document.forms` objects, containing a reference to the form element.

- [`rel`](https://developer.mozilla.org/en-US/docs/Web/HTML/Reference/Attributes/rel)
  - : Controls the annotations and what kinds of links the form creates. Annotations include [`external`](https://developer.mozilla.org/en-US/docs/Web/HTML/Reference/Attributes/rel#external), [`nofollow`](https://developer.mozilla.org/en-US/docs/Web/HTML/Reference/Attributes/rel#nofollow), [`opener`](https://developer.mozilla.org/en-US/docs/Web/HTML/Reference/Attributes/rel#opener), [`noopener`](https://developer.mozilla.org/en-US/docs/Web/HTML/Reference/Attributes/rel#noopener), and [`noreferrer`](https://developer.mozilla.org/en-US/docs/Web/HTML/Reference/Attributes/rel#noreferrer). Link types include [`help`](https://developer.mozilla.org/en-US/docs/Web/HTML/Reference/Attributes/rel#help), [`prev`](https://developer.mozilla.org/en-US/docs/Web/HTML/Reference/Attributes/rel#prev), [`next`](https://developer.mozilla.org/en-US/docs/Web/HTML/Reference/Attributes/rel#next), [`search`](https://developer.mozilla.org/en-US/docs/Web/HTML/Reference/Attributes/rel#search), and [`license`](https://developer.mozilla.org/en-US/docs/Web/HTML/Reference/Attributes/rel#license). The [`rel`](https://developer.mozilla.org/en-US/docs/Web/HTML/Reference/Attributes/rel) value is a space-separated list of these enumerated values.

### Attributes for form submission

The following attributes control behavior during form submission.

- `action`
  - : The URL that processes the form submission. This value can be overridden by a [`formaction`](https://developer.mozilla.org/en-US/docs/Web/HTML/Reference/Elements/button#formaction) attribute on a `<button>`, [`<input type="submit">`](https://developer.mozilla.org/en-US/docs/Web/HTML/Reference/Elements/input/submit), or [`<input type="image">`](https://developer.mozilla.org/en-US/docs/Web/HTML/Reference/Elements/input/image) element. This attribute is ignored when `method="dialog"` is set.
- `enctype`
  - : If the value of the `method` attribute is `post`, `enctype` is the [MIME type](https://en.wikipedia.org/wiki/Mime_type) of the form submission. Possible values:
    - `application/x-www-form-urlencoded`: The default value.
    - `multipart/form-data`: Use this if the form contains `<input>` elements with `type=file`.
    - `text/plain`: Useful for debugging purposes.

    This value can be overridden by [`formenctype`](https://developer.mozilla.org/en-US/docs/Web/HTML/Reference/Elements/button#formenctype) attributes on `<button>`, [`<input type="submit">`](https://developer.mozilla.org/en-US/docs/Web/HTML/Reference/Elements/input/submit), or [`<input type="image">`](https://developer.mozilla.org/en-US/docs/Web/HTML/Reference/Elements/input/image) elements.

- `method`
  - : The [HTTP](https://developer.mozilla.org/en-US/docs/Web/HTTP) method to submit the form with.
    The only allowed methods/values are (case insensitive):
    - `post`: The `POST` method; form data sent as the [request body](https://developer.mozilla.org/en-US/docs/Web/API/Request/body).
    - `get` (default): The `GET`; form data appended to the `action` URL with a `?` separator. Use this method when the form [has no side effects](https://developer.mozilla.org/en-US/docs/Glossary/Idempotent).
    - `dialog`: When the form is inside a `<dialog>`, closes the dialog and causes a `submit` event to be fired on submission, without submitting data or clearing the form.

    This value is overridden by [`formmethod`](https://developer.mozilla.org/en-US/docs/Web/HTML/Reference/Elements/button#formmethod) attributes on `<button>`, [`<input type="submit">`](https://developer.mozilla.org/en-US/docs/Web/HTML/Reference/Elements/input/submit), or [`<input type="image">`](https://developer.mozilla.org/en-US/docs/Web/HTML/Reference/Elements/input/image) elements.

- `novalidate`
  - : This Boolean attribute indicates that the form shouldn't be validated when submitted. If this attribute is not set (and therefore the form **_is_** validated), it can be overridden by a [`formnovalidate`](https://developer.mozilla.org/en-US/docs/Web/HTML/Reference/Elements/button#formnovalidate) attribute on a `<button>`, [`<input type="submit">`](https://developer.mozilla.org/en-US/docs/Web/HTML/Reference/Elements/input/submit), or [`<input type="image">`](https://developer.mozilla.org/en-US/docs/Web/HTML/Reference/Elements/input/image) element belonging to the form.
- `target`
  - : Indicates where to display the response after submitting the form. It is a name/keyword for a _browsing context_ (for example, tab, window, or iframe). The following keywords have special meanings:
    - `_self` (default): Load into the same browsing context as the current one.
    - `_blank`: Load into a new unnamed browsing context. This provides the same behavior as setting [`rel="noopener"`](#rel) which does not set [`window.opener`](https://developer.mozilla.org/en-US/docs/Web/API/Window/opener).
    - `_parent`: Load into the parent browsing context of the current one. If no parent, behaves the same as `_self`.
    - `_top`: Load into the top-level browsing context (i.e., the browsing context that is an ancestor of the current one and has no parent). If no parent, behaves the same as `_self`.
    - `_unfencedTop`: Load the response from a form inside an embedded [fenced frame](https://developer.mozilla.org/en-US/docs/Web/API/Fenced_frame_API) into the top-level frame (i.e., traversing beyond the root of the fenced frame, unlike other reserved destinations). Only available inside fenced frames.

    This value can be overridden by a [`formtarget`](https://developer.mozilla.org/en-US/docs/Web/HTML/Reference/Elements/button#formtarget) attribute on a `<button>`, [`<input type="submit">`](https://developer.mozilla.org/en-US/docs/Web/HTML/Reference/Elements/input/submit), or [`<input type="image">`](https://developer.mozilla.org/en-US/docs/Web/HTML/Reference/Elements/input/image) element.

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/HTML/Reference/Elements/form. Licence: CC BY-SA 2.5, code examples CC0.
