# KeyboardEvent: Instance properties

_This interface also inherits properties of its parents, `UIEvent` and `Event`._

- `KeyboardEvent.altKey` (read-only)
  - : Returns a boolean value that is `true` if the <kbd>Alt</kbd> (<kbd>Option</kbd> or <kbd>⌥</kbd> on macOS) key was active when the key event was generated.

- `KeyboardEvent.code` (read-only)
  - : Returns a string with the code value of the physical key represented by the event.

    > [!WARNING]
    > This ignores the user's keyboard layout, so that if the user presses the key at the "Y" position in a QWERTY keyboard layout (near the middle of the row above the home row), this will always return "KeyY", even if the user has a QWERTZ keyboard (which would mean the user expects a "Z" and all the other properties would indicate a "Z") or a Dvorak keyboard layout (where the user would expect an "F"). If you want to display the correct keystrokes to the user, you can use `Keyboard.getLayoutMap()`.

- `KeyboardEvent.ctrlKey` (read-only)
  - : Returns a boolean value that is `true` if the <kbd>Ctrl</kbd> key was active when the key event was generated.

- `KeyboardEvent.isComposing` (read-only)
  - : Returns a boolean value that is `true` if the event is fired between after `compositionstart` and before `compositionend`.
- `KeyboardEvent.key` (read-only)
  - : Returns a string representing the key value of the key represented by the event.
- `KeyboardEvent.location` (read-only)
  - : Returns a number representing the location of the key on the keyboard or other input device. A list of the constants identifying the locations is shown above in [Keyboard locations](#keyboard_locations).
- `KeyboardEvent.metaKey` (read-only)
  - : Returns a boolean value that is `true` if the <kbd>Meta</kbd> key (on Mac keyboards, the <kbd>⌘ Command</kbd> key; on Windows keyboards, the Windows key (<kbd>⊞</kbd>)) was active when the key event was generated.

- `KeyboardEvent.repeat` (read-only)
  - : Returns a boolean value that is `true` if the key is being held down such that it is automatically repeating.
- `KeyboardEvent.shiftKey` (read-only)
  - : Returns a boolean value that is `true` if the <kbd>Shift</kbd> key was active when the key event was generated.

### Obsolete properties

- `KeyboardEvent.charCode` (deprecated) (read-only)
  - : Returns a number representing the Unicode reference number of the key; this property is used only by the `keypress` event. For keys whose `char` property contains multiple characters, this is the Unicode value of the first character in that property. In Firefox 26 this returns codes for printable characters.

- `KeyboardEvent.keyCode` (deprecated) (read-only)
  - : Returns a number representing a system and implementation dependent numerical code identifying the unmodified value of the pressed key.

- `KeyboardEvent.keyIdentifier` (not standard) (deprecated) (read-only)
  - : This property is non-standard and has been deprecated in favor of `KeyboardEvent.key`. It was part of an old version of DOM Level 3 Events.

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/API/KeyboardEvent. Licence: CC BY-SA 2.5, code examples CC0.
