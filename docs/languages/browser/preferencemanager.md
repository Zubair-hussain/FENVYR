# PreferenceManager

> This is experimental.

The **`PreferenceManager`** interface of the [User Preferences API](https://developer.mozilla.org/en-US/docs/Web/API/User_Preferences_API) provides access to `PreferenceObject` objects used to query and modify user preferences.

The `PreferenceManager` for the current document can be accessed via the `Navigator.preferences` property.

The `PreferenceManager` interface inherits from `EventTarget`.

## Instance properties

- `PreferenceManager.colorScheme` (read-only) (experimental)
  - : A `PreferenceObject` used to override the user's preference for the [color scheme](https://developer.mozilla.org/en-US/docs/Web/CSS/Reference/At-rules/@media/prefers-color-scheme) of the site.
- `PreferenceManager.contrast` (read-only) (experimental)
  - : A `PreferenceObject` used to override the user's preference for the [contrast](https://developer.mozilla.org/en-US/docs/Web/CSS/Reference/At-rules/@media/prefers-contrast) of the site.
- `PreferenceManager.reducedMotion` (read-only) (experimental)
  - : A `PreferenceObject` used to override the user's preference for the [reduced motion](https://developer.mozilla.org/en-US/docs/Web/CSS/Reference/At-rules/@media/prefers-reduced-motion) of the site.
- `PreferenceManager.reducedTransparency` (read-only) (experimental)
  - : A `PreferenceObject` used to override the user's preference for the [reduced transparency](https://developer.mozilla.org/en-US/docs/Web/CSS/Reference/At-rules/@media/prefers-reduced-transparency) of the site.
- `PreferenceManager.reducedData` (read-only) (experimental)
  - : A `PreferenceObject` used to override the user's preference for the [reduced data](https://developer.mozilla.org/en-US/docs/Web/CSS/Reference/At-rules/@media/prefers-reduced-data) of the site.

## Examples

### Basic usage

This example demonstrates how to query the user's preferred color scheme.

```js
if (navigator.preferences.colorScheme.value === "dark") {
  // The user prefers a dark color scheme.
} else {
  // The user prefers a light color scheme.
}
```

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/API/PreferenceManager. Licence: CC BY-SA 2.5, code examples CC0.
