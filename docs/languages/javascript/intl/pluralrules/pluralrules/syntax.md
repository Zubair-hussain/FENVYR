# Intl.PluralRules() constructor: Syntax

```js
new Intl.PluralRules()
new Intl.PluralRules(locales)
new Intl.PluralRules(locales, options)
```

> [!NOTE]
> `Intl.PluralRules()` can only be constructed with [`new`](https://developer.mozilla.org/en-US/docs/Web/JavaScript/Reference/Operators/new). Attempting to call it without `new` throws a `TypeError`.

### Parameters

- `locales` (optional)
  - : A string with a BCP 47 language tag or an `Intl.Locale` instance, or an array of such locale identifiers. The runtime's default locale is used when `undefined` is passed or when none of the specified locale identifiers is supported. For the general form and interpretation of the `locales` argument, see [the parameter description on the `Intl` main page](https://developer.mozilla.org/en-US/docs/Web/JavaScript/Reference/Global_Objects/Intl#locales_argument).
- `options` (optional)
  - : An object containing the following properties, in the order they are retrieved (all of them are optional):
    - `localeMatcher`
      - : The locale matching algorithm to use. Possible values are `"lookup"` and `"best fit"`; the default is `"best fit"`. For information about this option, see [Locale identification and negotiation](https://developer.mozilla.org/en-US/docs/Web/JavaScript/Reference/Global_Objects/Intl#locale_identification_and_negotiation).
    - `type`
      - : The type to use. Possible values are:
        - `"cardinal"` (default)
          - : For cardinal numbers (referring to the quantity of things).
        - `"ordinal"`
          - : For ordinal number (referring to the ordering or ranking of things, e.g., "1st", "2nd", "3rd" in English).

    `Intl.PluralRules()` supports a number of options from `Intl.NumberFormat()`. They ensure that a number formatted by `NumberFormat` and the pluralized word selected based on this number can be joined together to form a grammatical phrase.

    The following options have the same meaning as the [`Intl.NumberFormat()` notation options](https://developer.mozilla.org/en-US/docs/Web/JavaScript/Reference/Global_Objects/Intl/NumberFormat/NumberFormat#other_options):
    - `notation`
      - : The formatting that should be displayed for the number. Possible values are:
        - `"standard"` (default)
          - : Plain number formatting.
        - `"scientific"`
          - : Return the order-of-magnitude for formatted number.
        - `"engineering"`
          - : Return the exponent of ten when divisible by three.
        - `"compact"`
          - : String representing exponent; defaults to using the "short" form.
    - `compactDisplay`
      - : Only used when `notation` is `"compact"`. Possible values are `"short"` and `"long"`; the default is `"short"`.

    The following options have the same meaning as the [`Intl.NumberFormat()` digit options](https://developer.mozilla.org/en-US/docs/Web/JavaScript/Reference/Global_Objects/Intl/NumberFormat/NumberFormat#digit_options):
    - `minimumIntegerDigits`
    - `minimumFractionDigits`
    - `maximumFractionDigits`
    - `minimumSignificantDigits`
    - `maximumSignificantDigits`
    - `roundingPriority`
    - `roundingIncrement`
    - `roundingMode`
    - `trailingZeroDisplay`

    The `style` option from `Intl.NumberFormat` is always assumed to be `"decimal"`.

### Exceptions

- `RangeError`
  - : Thrown if `locales` or `options` contain invalid values.
- `TypeError`
  - : Thrown if `roundingIncrement` is not `1` and is combined with either significant-digit rounding or a `roundingPriority` other than `"auto"`.

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/JavaScript/Reference/Global_Objects/Intl/PluralRules/PluralRules. Licence: CC BY-SA 2.5, code examples CC0.
