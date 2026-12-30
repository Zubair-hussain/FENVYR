# Metadata

> This is not standard.
> This is experimental.

The **`Metadata`** interface contains information about a file system entry. This metadata includes the file's size and modification date and time.

> [!NOTE]
> This interface isn't available through the global scope; instead, you obtain a `Metadata` object describing a `FileSystemEntry` using the method `FileSystemEntry.getMetadata()`.

## Instance properties

- `modificationTime` (read-only) (experimental) (not standard)
  - : A `Date` object indicating the date and time the entry was modified.
- `size` (read-only) (experimental) (not standard)
  - : A 64-bit unsigned integer indicating the size of the entry in bytes.

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/API/Metadata. Licence: CC BY-SA 2.5, code examples CC0.
