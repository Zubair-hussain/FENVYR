# PreferenceObject

> This is experimental.

The **`PreferenceObject`** interface of the [User Preferences API](https://developer.mozilla.org/en-US/docs/Web/API/User_Preferences_API) provides attributes and methods for reading and overriding user preferences.

Use the document's `PreferenceManager` (accessed via `Navigator.preferences`) to get access to the `PreferenceObject` objects representing each available preference.

The `PreferenceManager` interface inherits from `EventTarget`.

## Instance properties

- `PreferenceObject.override` (read-only) (experimental)
  - : The override value if set, `null` otherwise.
- `PreferenceObject.value` (read-only) (experimental)
  - : The override value if set, the UA default otherwise.
- `PreferenceObject.validValues` (read-only) (experimental)
  - : The valid values for the override.

## Instance methods

- `PreferenceObject.clearOverride()` (experimental)
  - : Resets any previously set override to `null` and fires the `change` event.
- `PreferenceObject.requestOverride()` (experimental)
  - : Requests an override of the preference and fires the `change` event on success.

## Events

- `change` (experimental)
  - : Fired when the override is set or reset.

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/API/PreferenceObject. Licence: CC BY-SA 2.5, code examples CC0.
