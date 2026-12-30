# Document: execCommand() method

> This is not standard.

> [!NOTE]
> Although the `execCommand()` method is deprecated, there are still some valid use cases that do not yet have viable alternatives. For example, unlike direct DOM manipulation, modifications performed by `execCommand()` preserve the undo buffer (edit history). For these use cases, you can still use this method, but test to ensure cross-browser compatibility, such as by using `document.queryCommandSupported()`.

The **`execCommand`** method implements multiple different commands. Some of them provide access to the clipboard, while others are for editing [form inputs](https://developer.mozilla.org/en-US/docs/Web/HTML/Reference/Elements/input), [`contenteditable`](https://developer.mozilla.org/en-US/docs/Web/HTML/Reference/Global_attributes/contenteditable) elements or entire documents (when switched to [design mode](https://developer.mozilla.org/en-US/docs/Web/API/Document/designMode)).

To access the clipboard, the newer [Clipboard API](https://developer.mozilla.org/en-US/docs/Web/API/Clipboard_API) is recommended over `execCommand()`.

Most commands affect the document's [selection](https://developer.mozilla.org/en-US/docs/Web/API/Selection). For example, some commands (bold, italics, etc.) format the currently selected text, while others delete the selection, insert new elements (replacing the selection) or affect an entire line (indenting). Only the currently active editable element can be modified, but some commands (e.g., `copy`) can work without an editable element.

> [!NOTE]
> Modifications performed by `execCommand()` may or may not trigger `beforeinput` and `input` events, depending on the browser and configuration. If triggered, the handlers for the events will run before `execCommand()` returns. Authors need to be careful about such recursive calls, especially if they call `execCommand()` in response to these events. From Firefox 82, nested `execCommand()` calls will always fail, see [bug 1634262](https://bugzil.la/1634262).

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/API/Document/execCommand. Licence: CC BY-SA 2.5, code examples CC0.
