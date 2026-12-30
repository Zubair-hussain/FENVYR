# Internationalization: Overview

The `Intl` object is very use-case driven. It provides a separate object for each use case that requires locale-specific logic. Currently, it provides the following functionalities:

- [Getting information about a locale](#locale_information) using `Intl.Locale`.
- [Formatting data](#formatting_data) using `Intl.DateTimeFormat`, `Intl.DurationFormat`, `Intl.ListFormat`, `Intl.NumberFormat`, and `Intl.RelativeTimeFormat`.
- [Collation](#collation) (i.e., comparing strings for sorting or searching) using `Intl.Collator`.
- [Selecting plural forms](#plural_rules) using `Intl.PluralRules`.
- [Segmenting text](#segmentation) into units such as words, sentences, or graphemes using `Intl.Segmenter`.
- [Getting the displayed name](#display_names) for currencies, languages, scripts, regions, and time zones using `Intl.DisplayNames`.

Most `Intl` APIs share a similar design (`Intl.Locale` is the only exception). You start by constructing an instance with the desired locale and options. This defines a set of rules for the desired operation (formatting, collation, segmentation, etc.). Then, when you call the method on the instance, such as `format()`, `compare()`, or `segment()`, the object applies the specified rule to the passed data.

```js
// 1. Construct a formatter object, specifying the locale and formatting options:
const price = new Intl.NumberFormat("en-US", {
  style: "currency",
  currency: "USD",
});

// 2. Use the `format` method of the formatter object to format a number:
console.log(price.format(5.259)); // $5.26
```

The general signature of the constructor is:

```js
new Intl.SomeObject(locales, options)
```

- `locales` (optional)
  - : A string with a BCP 47 language tag or an `Intl.Locale` instance, or an array of such locale identifiers. The runtime's default locale is used when `undefined` is passed or when none of the specified locale identifiers is supported. For the general form and interpretation of the `locales` argument, see [the parameter description on the `Intl` main page](https://developer.mozilla.org/en-US/docs/Web/JavaScript/Reference/Global_Objects/Intl#locales_argument).
- `options` (optional)
  - : An object containing properties that customize specific aspects of the operation, which is key to understanding how to use each `Intl` object.

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/JavaScript/Guide/Internationalization. Licence: CC BY-SA 2.5, code examples CC0.
