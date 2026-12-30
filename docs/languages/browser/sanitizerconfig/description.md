# SanitizerConfig: Description

A **`SanitizerConfig`** specifies what elements, attributes, comments, and processing instructions are allowed or should be removed when inserting strings of HTML into an `Element` or `ShadowRoot`, or when parsing an HTML string into a `Document`.

An instance of this type can be passed to the `Sanitizer()` constructor to configure a `Sanitizer`, and is returned by `Sanitizer.get()`.
It can also be passed as the `option.sanitizer` parameter when calling the [sanitization methods](https://developer.mozilla.org/en-US/docs/Web/API/HTML_Sanitizer_API#sanitization_methods):

- `setHTML()` or `setHTMLUnsafe()` on `Element`.
- `setHTML()` or `setHTMLUnsafe()` on `ShadowRoot`.
- [`Document.parseHTML()`](https://developer.mozilla.org/en-US/docs/Web/API/Document/parseHTML_static) or [`Document.parseHTMLUnsafe()`](https://developer.mozilla.org/en-US/docs/Web/API/Document/parseHTMLUnsafe_static) static methods.

### Valid configuration

The configuration object structure allows for the declaration of filter options that are contradictory or redundant, such as specifying an element in both allow and remove lists, or listing an attribute in a list multiple times.
In order to avoid any ambiguity, methods that take a `SanitizerConfig` instance require that a _valid_ configuration object be passed, and will throw a `TypeError` if an invalid configuration is used.

In a valid sanitizer configuration:

- Either the `elements` or `removeElements` array may be defined, but not both.

  > [!NOTE]
  > It is impossible to define per-element attributes if the `removeElements` array is defined, because these are added to elements in the `elements` array.

- Either the global `attributes` or `removeAttributes` array may be defined, but not both
- The `replaceWithChildrenElements` array, if defined, may not have any elements in common with `elements` or `removeElements`
- No array may contain duplicate elements or attributes
- If the global `attributes` array is defined:
  - An element may define any or none of `attributes` and `removeAttributes`
  - An element's `attributes` must not share any values in common with the global `attributes` array
  - An element's `removeAttributes` array may only contain values that are also present in the global `attributes` array.
  - If `dataAttributes` is `true` the global and element attribute arrays must not contain `data-*` attributes (since these will automatically be allowed).
- If the global `removeAttributes` array is defined:
  - An element may specify either `attributes` or `removeAttributes`, but not both
  - An element's `attributes` or `removeAttributes` array, depending on which (if either) is defined, must not share any values in common with the global `removeAttributes` array.
  - The `dataAttributes` boolean must not be defined.

The empty object `{}` is a valid configuration.

> [!NOTE]
> The conditions above are from the perspective of a web developer.
> The [validity check defined in the specification](https://html.spec.whatwg.org/multipage/dynamic-markup-insertion.html#dom-sanitizerconfig-valid) is slightly different because it is executed after canonicalization of the configuration, such as adding `removeElements` when both are missing, and adding default namespaces.

### Allow and remove configurations

One of the main implications of the previous section is that a valid configuration can specify either `elements` or `removeElements` arrays (but not both) and either the `attributes` or `removeAttributes` arrays (but not both).

A configuration that has the `elements` and/or `attributes` arrays is referred to as an [allow configuration](https://developer.mozilla.org/en-US/docs/Web/API/HTML_Sanitizer_API#allow_configurations), as it defines the sanitization behavior in terms of the values that are allowed to be present in the output.
A [remove configuration](https://developer.mozilla.org/en-US/docs/Web/API/HTML_Sanitizer_API#remove_configurations) is one that has either of `removeElements` and/or `removeAttributes`, and defines the behavior in terms of the values that will be removed from the output.

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/API/SanitizerConfig. Licence: CC BY-SA 2.5, code examples CC0.
