# Plugin

The `Plugin` interface provides information about a browser plugin.

> [!NOTE]
> Own properties of `Plugin` objects are no longer enumerable in the latest browser versions.

## Instance properties

- `Plugin.description` (read-only) (deprecated)
  - : A human-readable description of the plugin.
- `Plugin.filename` (read-only) (deprecated)
  - : The filename of the plugin file.
- `Plugin.name` (read-only) (deprecated)
  - : The name of the plugin.

## Instance methods

- `Plugin.item` (deprecated)
  - : Returns the MIME type of a supported content type, given the index number into a list of supported types.
- `Plugin.namedItem` (deprecated)
  - : Returns the MIME type of a supported item.

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/API/Plugin. Licence: CC BY-SA 2.5, code examples CC0.
