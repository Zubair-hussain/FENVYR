# Document: execCommand() method: Syntax

```js
execCommand(commandName, showDefaultUI, valueArgument)
```

### Parameters

- `commandName`
  - : A string specifying the name of the command to execute. The following commands are specified:
    - `backColor`
      - : Changes the document background color. In `styleWithCss` mode, it affects the background color of the containing block instead. This requires a `&lt;color&gt;` value string to be passed in as a value argument.
    - `bold`
      - : Toggles bold on/off for the selection or at the insertion point.
    - `contentReadOnly`
      - : Makes the content document either read-only or editable. This requires a boolean true/false as the value argument.
    - `copy`
      - : Copies the current selection to the clipboard. Conditions of having this behavior enabled vary from one browser to another, and have evolved over time. Check the compatibility table to determine if you can use it in your case.
    - `createLink`
      - : Creates a hyperlink from the selection, but only if there is a selection. Requires a URI string as a value argument for the hyperlink's `href`. The URI must contain at least a single character, which may be whitespace.
    - `cut`
      - : Removes the current selection and copies it to the clipboard. When this behavior is enabled varies between browsers, and its conditions have evolved over time. Check [the compatibility table](#browser_compatibility) for usage details.
    - `decreaseFontSize`
      - : Adds a `<small>` tag around the selection or at the insertion point.
    - `defaultParagraphSeparator`
      - : Changes the paragraph separator used when new paragraphs are created in editable text regions.
    - `delete`
      - : Deletes the current selection.
    - `enableAbsolutePositionEditor`
      - : Enables or disables the grabber that allows absolutely-positioned elements to be moved around. The grabber is disabled by default since Firefox 64 ([Firefox bug 1490641](https://bugzil.la/1490641)).
    - `enableInlineTableEditing`
      - : Enables or disables the table row/column insertion and deletion controls. The controls are disabled by default since Firefox 64 ([Firefox bug 1490641](https://bugzil.la/1490641)).
    - `enableObjectResizing`
      - : Enables or disables the resize handles on images, tables, and absolutely-positioned elements and other resizable objects. The handles are disabled by default since Firefox 64 ([Firefox bug 1490641](https://bugzil.la/1490641)).
    - `fontName`
      - : Changes the font name for the selection or at the insertion point. This requires a font name string (like `"Arial"`) as a value argument.
    - `fontSize`
      - : Changes the font size for the selection or at the insertion point. This requires an integer from `1` - `7` as a value argument.
    - `foreColor`
      - : Changes a font color for the selection or at the insertion point. This requires a hexadecimal color value string as a value argument.
    - `formatBlock`
      - : Adds an HTML block-level element around the line containing the current selection, replacing the block element containing the line if one exists (in Firefox, `<blockquote>` is the exception — it will wrap any containing block element). Requires a tag-name string as a value argument. Virtually all block-level elements can be used. (Legacy Edge only supports heading tags `H1` – `H6`, `ADDRESS`, and `PRE`, which must be wrapped in angle brackets, such as `"<H1>"`.)
    - `forwardDelete`
      - : Deletes the character ahead of the [cursor](https://en.wikipedia.org/wiki/Cursor_%28computers%29)'s position, identical to hitting the Delete key on a Windows keyboard.
    - `heading`
      - : Adds a heading element around a selection or insertion point line. Requires the tag-name string as a value argument (i.e., `"H1"`, `"H6"`). (Not supported by Safari.)
    - `hiliteColor`
      - : Changes the background color for the selection or at the insertion point. Requires a color value string as a value argument. `useCSS` must be `true` for this to function.
    - `increaseFontSize`
      - : Adds a `<big>` tag around the selection or at the insertion point.
    - `indent`
      - : Indents the line containing the selection or insertion point. In Firefox, if the selection spans multiple lines at different levels of indentation, only the least indented lines in the selection will be indented.
    - `insertBrOnReturn`
      - : Controls whether the Enter key inserts a `<br>` element, or splits the current block element into two.
    - `insertHorizontalRule`
      - : Inserts a `<hr>` element at the insertion point, or replaces the selection with it.
    - `insertHTML`
      - : Inserts a `TrustedHTML` instance or string of HTML markup at the insertion point (deletes selection).
        This requires valid HTML markup.

        > [!WARNING]
        > The input is parsed as HTML and written into the DOM.
        > APIs like this are known as [injection sinks](https://developer.mozilla.org/en-US/docs/Web/API/Trusted_Types_API#concepts_and_usage), and are potentially a vector for [cross-site scripting (XSS)](https://developer.mozilla.org/en-US/docs/Web/Security/Attacks/XSS) attacks, if the input originally came from an attacker.
        >
        > You can mitigate this risk by always assigning `TrustedHTML` objects instead of strings and [enforcing trusted types](https://developer.mozilla.org/en-US/docs/Web/API/Trusted_Types_API#using_a_csp_to_enforce_trusted_types).
        > See the [Trusted Types API](https://developer.mozilla.org/en-US/docs/Web/API/Trusted_Types_API) for more information.

    - `insertImage`
      - : Inserts an image at the insertion point (deletes selection). Requires a URL string for the image's `src` as a value argument. The requirements for this string are the same as `createLink`.
    - `insertLineBreak`
      - : Deletes the selection, and replaces it with a [line break element](https://developer.mozilla.org/en-US/docs/Web/HTML/Reference/Elements/br).
    - `insertOrderedList`
      - : Creates a [numbered ordered list](https://developer.mozilla.org/en-US/docs/Web/HTML/Reference/Elements/ol) for the selection or at the insertion point.
    - `insertUnorderedList`
      - : Creates a [bulleted unordered list](https://developer.mozilla.org/en-US/docs/Web/HTML/Reference/Elements/ul) for the selection or at the insertion point.
    - `insertParagraph`
      - : Inserts a [paragraph](https://developer.mozilla.org/en-US/docs/Web/HTML/Reference/Elements/p) around the selection or the current line.
    - `insertText`
      - : Inserts the given plain text at the insertion point (deletes selection).
    - `italic`
      - : Toggles italics on/off for the selection or at the insertion point.
    - `justifyCenter`
      - : Centers the selection or insertion point.
    - `justifyFull`
      - : Justifies the selection or insertion point.
    - `justifyLeft`
      - : Justifies the selection or insertion point to the left.
    - `justifyRight`
      - : Right-justifies the selection or the insertion point.
    - `outdent`
      - : Outdents the line containing the selection or insertion point.
    - `paste`
      - : Pastes the clipboard contents at the insertion point (replaces current selection).

        This feature is specified as disabled for _web content_, but has been implemented via the [Clipboard API](https://developer.mozilla.org/en-US/docs/Web/API/Clipboard_API#security_considerations) on some browsers.
        On these browsers the feature requires transient activation, and acknowledgement of a popup UI when pasting cross-origin content.
        See the [Browser compatibility table](#browser_compatibility) for more information.

    - `redo`
      - : Redoes the previous undo command.
    - `removeFormat`
      - : Removes all formatting from the current selection.
    - `selectAll`
      - : Selects all of the content of the editable region.
    - `strikeThrough`
      - : Toggles strikethrough on/off for the selection or at the insertion point.
    - `subscript`
      - : Toggles [subscript](https://developer.mozilla.org/en-US/docs/Web/HTML/Reference/Elements/sub) on/off for the selection or at the insertion point.
    - `superscript`
      - : Toggles [superscript](https://developer.mozilla.org/en-US/docs/Web/HTML/Reference/Elements/sup) on/off for the selection or at the insertion point.
    - `underline`
      - : Toggles [underline](https://developer.mozilla.org/en-US/docs/Web/HTML/Reference/Elements/u) on/off for the selection or at the insertion point.
    - `undo`
      - : Undoes the last executed command.
    - `unlink`
      - : Removes the [anchor element](https://developer.mozilla.org/en-US/docs/Web/HTML/Reference/Elements/a) from a selected hyperlink.
    - `useCSS` (deprecated)
      - : Toggles the use of HTML tags or CSS for the generated markup. Requires a boolean true/false as a value argument.
        > [!NOTE]
        > This argument is logically backwards (i.e., use `false` to use CSS,
        > `true` to use HTML). This has been deprecated in favor of `styleWithCSS`.
    - `styleWithCSS`
      - : Replaces the `useCSS` command. `true` modifies/generates `style` attributes in markup, false generates presentational elements.
    - `AutoUrlDetect`
      - : Changes the browser auto-link behavior.

- `showDefaultUI`
  - : A boolean value indicating whether the default user interface should be shown. This is not implemented in Mozilla.
- `valueArgument`
  - : For commands which require an input argument, is a string providing that information. For example, `insertImage` requires the URL of the image to insert. Specify `null` if no argument is needed.

### Return value

A boolean value that is `false` if the command is unsupported or disabled.

> [!NOTE]
> `document.execCommand()` only returns
> `true` if it is invoked as part of a user interaction. You can't use it to
> verify browser support before calling a command.

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/API/Document/execCommand. Licence: CC BY-SA 2.5, code examples CC0.
