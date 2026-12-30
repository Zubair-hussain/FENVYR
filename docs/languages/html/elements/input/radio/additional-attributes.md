# `<input type="radio">` HTML attribute value: Additional attributes

In addition to the common attributes shared by all `<input>` elements, `radio` inputs support the following attributes.

- `checked`
  - : A Boolean attribute which, if present, indicates that this radio button is the default selected one in the group.

    Unlike other browsers, Firefox by default [persists the dynamic checked state](https://stackoverflow.com/questions/5985839/bug-with-firefox-disabled-attribute-of-input-not-resetting-when-refreshing) of an `<input>` across page loads. Use the [`autocomplete`](https://developer.mozilla.org/en-US/docs/Web/HTML/Reference/Elements/input#autocomplete) attribute to control this feature.

- `value`
  - : The `value` attribute is one which all `<input>`s share; however, it serves a special purpose for inputs of type `radio`: when a form is submitted, only radio buttons which are currently checked are submitted to the server, and the reported value is the value of the `value` attribute. If the `value` is not otherwise specified, it is the string `on` by default. This is demonstrated in the section [Value](#value) above.

- [`required`](https://developer.mozilla.org/en-US/docs/Web/HTML/Reference/Attributes/required)
  - : The `required` attribute is one which most `<input>`s share. If any radio button in a same-named group of radio buttons has the `required` attribute, a radio button in that group must be checked, although it doesn't have to be the one with the attribute applied.

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/HTML/Reference/Elements/input/radio. Licence: CC BY-SA 2.5, code examples CC0.
