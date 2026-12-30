# File System API: Interfaces

- `FileSystemChangeRecord` (experimental)
  - : Contains details of a single change observed by a `FileSystemObserver`.
- `FileSystemHandle`
  - : An object which represents a file or directory entry. Multiple handles can represent the same entry. For the most part you do not work with `FileSystemHandle` directly but rather its child interfaces `FileSystemFileHandle` and `FileSystemDirectoryHandle`.
- `FileSystemFileHandle`
  - : Provides a handle to a file system entry.
- `FileSystemDirectoryHandle`
  - : Provides a handle to a file system directory.
- `FileSystemObserver` (experimental)
  - : Provides a mechanism to observe changes to selected files or directories.
- `FileSystemSyncAccessHandle`
  - : Provides a synchronous handle to a file system entry, which operates in-place on a single file on disk. The synchronous nature of the file reads and writes allows for higher performance for critical methods in contexts where asynchronous operations come with high overhead, e.g., [WebAssembly](https://developer.mozilla.org/en-US/docs/WebAssembly). This class is only accessible inside dedicated [Web Workers](https://developer.mozilla.org/en-US/docs/Web/API/Web_Workers_API) for files within the [origin private file system](#origin_private_file_system).
- `FileSystemWritableFileStream`
  - : A `WritableStream` object with additional convenience methods, which operates on a single file on disk.

### Extensions to other interfaces

- `Window.showDirectoryPicker()`
  - : Displays a directory picker which allows the user to select a directory.
- `Window.showOpenFilePicker()`
  - : Shows a file picker that allows a user to select a file or multiple files.
- `Window.showSaveFilePicker()`
  - : Shows a file picker that allows a user to save a file.
- `DataTransferItem.getAsFileSystemHandle()`
  - : Returns a `Promise` that fulfills with a `FileSystemFileHandle` if the dragged item is a file, or fulfills with a `FileSystemDirectoryHandle` if the dragged item is a directory.
- `StorageManager.getDirectory()`
  - : Used to obtain a reference to a `FileSystemDirectoryHandle` object allowing access to a directory and its contents, stored in the [origin private file system](https://developer.mozilla.org/en-US/docs/Web/API/File_System_API/Origin_private_file_system). Returns a `Promise` that fulfills with a `FileSystemDirectoryHandle` object.

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/API/File_System_API. Licence: CC BY-SA 2.5, code examples CC0.
