# Navigator: preferences property

> This is experimental.

The **`preferences`** read-only property of the `Navigator` interface returns a `PreferenceManager` object for the current document. This is the entry point for the [User Preferences API](https://developer.mozilla.org/en-US/docs/Web/API/User_Preferences_API) functionality.

## Value

A `PreferenceManager` object.

## Examples

### Get color scheme preference

This example demonstrates how to query the user's preferred color scheme.

```js
if (navigator.preferences.colorScheme.value === "dark") {
  // The user prefers a dark color scheme.
} else {
  // The user prefers a light color scheme.
}
```

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/API/Navigator/preferences. Licence: CC BY-SA 2.5, code examples CC0.
