# KeyboardEvent: getModifierState() method: "Accel" virtual modifier

> [!NOTE]
> The `"Accel"` virtual modifier has
> been effectively **deprecated** in current drafts of the DOM3 Events
> specification.

`getModifierState()` also accepts a deprecated virtual modifier named
`"Accel"`. `event.getModifierState("Accel")` returns
`true` when at least one of `KeyboardEvent.ctrlKey` or
`KeyboardEvent.metaKey` is `true`.

In old implementations and outdated specifications, it returned `true` when
a modifier which is the typical modifier key for the shortcut key is pressed. For
example, on Windows, pressing <kbd>Ctrl</kbd> key may make it return `true`.
However, on Mac, pressing <kbd>⌘ Command</kbd> key may make it return `true`.
Note that which modifier key makes it return true depends on platforms, browsers, and
user settings. For example, Firefox users can customize this with a pref,
`"ui.key.accelKey"`.

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/API/KeyboardEvent/getModifierState. Licence: CC BY-SA 2.5, code examples CC0.
