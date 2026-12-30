# `inputmode` HTML global attribute

The **`inputmode`** [global attribute](https://developer.mozilla.org/en-US/docs/Web/HTML/Reference/Global_attributes) is an [enumerated](https://developer.mozilla.org/en-US/docs/Glossary/Enumerated) attribute that hints at the type of data that might be entered by the user while editing the element or its contents.
This allows a browser to display an appropriate virtual keyboard.

It is used primarily on `<input>` elements, but is usable on any element in [`contenteditable`](https://developer.mozilla.org/en-US/docs/Web/HTML/Reference/Global_attributes/contenteditable) mode.

It's important to understand that the `inputmode` attribute doesn't cause any validity requirements to be enforced on input. To require that input conforms to a particular data type, choose an appropriate [`<input>`](https://developer.mozilla.org/en-US/docs/Web/HTML/Reference/Elements/input#input_types) element type. For specific guidance on choosing `<input>` types, see the [Value](#value) section.

## Value

The attribute can have any of the following values:

- `none`
  - : No virtual keyboard.
    For when the page implements its own keyboard input control.
- `text` (default value)
  - : Standard input keyboard for the user's current locale.
- `decimal`
  - : Fractional numeric input keyboard containing the digits and decimal separator for the user's locale (typically <kbd>.</kbd> or <kbd>,</kbd>).
    Devices may or may not show a minus key (<kbd>-</kbd>).
- `numeric`
  - : Numeric input keyboard, but only requires the digits 0–9.
    Devices may or may not show a minus key.
- `tel`
  - : A telephone keypad input, including the digits 0–9, the asterisk (<kbd>\*</kbd>), and the pound (<kbd>#</kbd>) key.
    Inputs that _require_ a telephone number should typically use ``<&lt;input type="tel"&gt;>`` instead.
- `search`
  - : A virtual keyboard optimized for search input.
    For instance, the [return/submit key](https://html.spec.whatwg.org/multipage/interaction.html#input-modalities:-the-enterkeyhint-attribute) may be labeled "Search", along with possible other optimizations.
    Inputs that _require_ a search query should typically use ``<&lt;input type="search"&gt;>`` instead.
- `email`
  - : A virtual keyboard optimized for entering email addresses.
    Typically includes the <kbd>@</kbd>character as well as other optimizations.
    Inputs that _require_ email addresses should typically use ``<&lt;input type="email"&gt;>`` instead.
- `url`
  - : A keypad optimized for entering URLs.
    This may have the <kbd>/</kbd> key more prominent, for example.
    Enhanced features could include history access and so on.
    Inputs that _require_ a URL should typically use ``<&lt;input type="url"&gt;>`` instead.

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/HTML/Reference/Global_attributes/inputmode. Licence: CC BY-SA 2.5, code examples CC0.
