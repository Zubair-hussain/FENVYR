# FileSystemFileEntry

The **`FileSystemFileEntry`** interface of the [File and Directory Entries API](https://developer.mozilla.org/en-US/docs/Web/API/File_and_Directory_Entries_API) represents a file in a file system. It offers properties describing the file's attributes, as well as the `file()` method, which creates a `File` object that can be used to read the file.

## Instance properties

_Inherits the properties of its parent interface, `FileSystemEntry`, but has no properties unique to this interface._

## Instance methods

- `createWriter()` (deprecated) (not standard)
  - : Returns a `FileWriter` object which can be used to write data into the file represented by the directory entry.
- `file()`
  - : Creates a new `File` object which can be used to read the file.

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/API/FileSystemFileEntry. Licence: CC BY-SA 2.5, code examples CC0.
