# Clipboard API: Concepts and usage

The _system clipboard_ is a data buffer belonging to the operating system hosting the browser, which is used for short-term data storage and/or data transfers between documents or applications.
It is usually implemented as an anonymous, temporary [data buffer](https://en.wikipedia.org/wiki/Data_buffer), sometimes called the _paste buffer_, that can be accessed from most or all programs within the environment via defined programming interfaces.

The Clipboard API allows users to asynchronously read and write text and other kinds of data to and from the system clipboard in [secure contexts](https://developer.mozilla.org/en-US/docs/Web/Security/Defenses/Secure_Contexts), provided the user has met the criteria outlined in the [Security considerations](#security_considerations).

The system clipboard is accessed through the `Navigator.clipboard` global.

### Text vs. multiple representations

The `Clipboard` interface offers two ways to work with clipboard data:

- `readText()` and `writeText()` can be used if you just want to read and write text from the clipboard.
- `read()` and `write()` allow you to read and write arrays of `ClipboardItem` objects to the system clipboard.
  Each `ClipboardItem` can hold several representations of the same content, keyed by [media type](https://developer.mozilla.org/en-US/docs/Web/HTTP/Guides/MIME_types).
  This enables data to be copied in multiple formats, such as an HTML table, a tab-separated plain text, or an image, and the pasting application to pick the best representation that it understands.
  For example, an application that can't render HTML could fall back gracefully to a text version.

  Note that some browsers/OS only allow one `ClipboardItem` to be written, and will error if more than one is attempted (see [`Clipboard.write()`](https://developer.mozilla.org/en-US/docs/Web/API/Clipboard/write#browser_compatibility) for more information).

Browsers are required to support `text/plain`, `text/html`, and `image/png` representations with `read()` and `write()`.
Other types, such as `image/svg+xml` and the custom formats described in the next section, are optional.
You can use `ClipboardItem.supports()` to check whether a particular format is supported (see [Reading and writing multiple representations](#reading_and_writing_multiple_representations) below for an example).

### Custom clipboard formats

A `ClipboardItem` can also carry a custom format: a [Media type ("MIME type")](https://developer.mozilla.org/en-US/docs/Web/HTTP/Guides/MIME_types) prefixed with `"web "` (the word "web" followed by a space).
This lets a web app define its own clipboard format for data that has no standard representation, without colliding with the OS's native clipboard formats or another site's custom formats.

Custom formats are useful because they can preserve information a standard representation can't, for example structured metadata alongside a visual or text version of the same content.
An app that recognizes its own custom format can paste it without data loss for users who copy from it, while other apps still receive whichever standard representations you also provide.
One important use case enabled by this feature is that you can copy and paste to your own application, either in the same page or running in different tabs.
Depending on the browser, you may also be able to paste into your app running in another browser, or into other applications that support the format.

Support for custom formats currently varies by browser, so check [Browser compatibility](#browser_compatibility) and `ClipboardItem.supports()` before relying on one.
See [Reading and writing custom formats](#reading_and_writing_custom_formats) below for a complete example.

### Clipboard and cut/copy/paste events

Events are fired as the result of `cut`, `copy`, and `paste` operations modifying the clipboard.
The events have a default action, for example the `copy` action copies the current selection to the system clipboard by default.
The default action can be overridden by the event handler — see each of the events for more information.

There is also a `clipboardchange` event fired directly on the `Clipboard` object whenever the system clipboard's contents are changed. This is useful for notifying apps of a change to the system clipboard, for example if they have their own clipboard that needs to be kept in sync.

See [Overriding cut, copy, and paste events](#overriding_cut_copy_and_paste_events) below for an example that overrides the `copy` and `paste` events, and listens for `cut` and `clipboardchange`.

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/API/Clipboard_API. Licence: CC BY-SA 2.5, code examples CC0.
