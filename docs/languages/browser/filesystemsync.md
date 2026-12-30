# FileSystemSync

> This is not standard.

In the [File and Directory Entries API](https://developer.mozilla.org/en-US/docs/Web/API/File_and_Directory_Entries_API), a `FileSystemSync` object represents a file system. It has two properties.

> [!WARNING]
> This interface is deprecated and is no more on the standard track.
> _Do not use it anymore._ Use the [File System API](https://developer.mozilla.org/en-US/docs/Web/API/File_System_API) instead.

## Instance properties

- `name` (read-only) (not standard) (deprecated)
  - : A string that represents the name of the file system. The name must be unique across the list of exposed file systems.
- `root` (read-only) (not standard) (deprecated)
  - : A `DirectoryEntry` that is the root directory of the file system.

## Description

The `FileSystemSync` object is your gateway to the entire API and you will use it a lot. So once you have a reference, cache the object in a global variable or class property.

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/API/FileSystemSync. Licence: CC BY-SA 2.5, code examples CC0.
