# EditContext API: Interfaces

- `EditContext` (experimental)
  - : The `EditContext` interface is a JavaScript reflection of the text edit context that's normally provided transparently by the browser when using standard editable regions such as `textarea`. `EditContext` provides the state of the text being edited, with information such as the text itself, the current selection, or the location of the text in the app's UI.
- `TextFormat` (experimental)
  - : The `TextFormat` interface is used to represent certain formats that should be applied to text ranges when the user is composing text within the IME composition window.
- `TextUpdateEvent` (experimental)
  - : The `TextUpdateEvent` interface is a [DOM event](https://developer.mozilla.org/en-US/docs/Web/API/Event) that represents a text or selection update in an editable text region that's attached to an `EditContext` instance.
- `TextFormatUpdateEvent` (experimental)
  - : The `TextFormatUpdateEvent` interface is a [DOM event](https://developer.mozilla.org/en-US/docs/Web/API/Event) that represents a list of text formats that an Input Method Editor (IME) window wants to apply to the text being composed in an editable region that's attached to an `EditContext` instance.
- `CharacterBoundsUpdateEvent` (experimental)
  - : The `CharacterBoundsUpdateEvent` interface is a [DOM event](https://developer.mozilla.org/en-US/docs/Web/API/Event) that represents a request from the operating system to know the bounds of certain characters within an editable region that's attached to an `EditContext` instance.

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/API/EditContext_API. Licence: CC BY-SA 2.5, code examples CC0.
