# Intl.ListFormat() constructor: Syntax

```js
new Intl.ListFormat()
new Intl.ListFormat(locales)
new Intl.ListFormat(locales, options)
```

> [!NOTE]
> `Intl.ListFormat()` can only be constructed with [`new`](https://developer.mozilla.org/en-US/docs/Web/JavaScript/Reference/Operators/new). Attempting to call it without `new` throws a `TypeError`.

### Parameters

- `locales` (optional)
  - : A string with a BCP 47 language tag or an `Intl.Locale` instance, or an array of such locale identifiers. The runtime's default locale is used when `undefined` is passed or when none of the specified locale identifiers is supported. For the general form and interpretation of the `locales` argument, see [the parameter description on the `Intl` main page](https://developer.mozilla.org/en-US/docs/Web/JavaScript/Reference/Global_Objects/Intl#locales_argument).
- `options` (optional)
  - : An object containing the following properties, in the order they are retrieved (all of them are optional):
    - `localeMatcher`
      - : The locale matching algorithm to use. Possible values are `"lookup"` and `"best fit"`; the default is `"best fit"`. For information about this option, see [Locale identification and negotiation](https://developer.mozilla.org/en-US/docs/Web/JavaScript/Reference/Global_Objects/Intl#locale_identification_and_negotiation).
    - `type`
      - : Indicates the type of grouping. Possible values are:
        - `"conjunction"` (default)
          - : For "and"-based grouping of the list items: "A, B, and C"
        - `"disjunction"`
          - : For "or"-based grouping of the list items: "A, B, or C"
        - `"unit"`
          - : For grouping the list items as a compound unit (neither "and"-based nor "or"-based): "A, B, C"
    - `style`
      - : The grouping style (for example, whether list separators and conjunctions are included). Possible values are:
        - `"long"` (default)
          - : The typical list format. For example, "A, B, and C"
        - `"short"`
          - : The spacing, the length or presence of a conjunction, and the separators may change. Usually, you would want the input elements to be abbreviated too. For example, "A, B, & C"
        - `"narrow"`
          - : Where possible, the list format is further abbreviated, so that the output is as short as possible. For example, "A, B, C"

### Exceptions

- `RangeError`
  - : Thrown if `locales` or `options` contain invalid values.

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/JavaScript/Reference/Global_Objects/Intl/ListFormat/ListFormat. Licence: CC BY-SA 2.5, code examples CC0.
