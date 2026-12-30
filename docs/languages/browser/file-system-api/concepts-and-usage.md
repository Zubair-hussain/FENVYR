# File System API: Concepts and Usage

This API allows interaction with files on a user's local device, or on a user-accessible network file system. Core functionality of this API includes reading files, writing or saving files, and access to directory structure.

Most of the interaction with files and directories is accomplished through handles. A parent `FileSystemHandle` class helps define two child classes: `FileSystemFileHandle` and `FileSystemDirectoryHandle`, for files and directories respectively.

The handles represent a file or directory on the user's system. You can first gain access to them by showing the user a file or directory picker using methods such as `window.showOpenFilePicker()` and `window.showDirectoryPicker()`. Once these are called, the file picker presents itself and the user selects either a file or directory. Once this happens successfully, a handle is returned.

You can also gain access to file handles via:

- The `DataTransferItem.getAsFileSystemHandle()` method of the `HTML Drag and Drop API`.
- The [File Handling API](https://developer.chrome.com/docs/capabilities/web-apis/file-handling).

Each handle provides its own functionality and there are a few differences depending on which one you are using (see the [interfaces](#interfaces) section for specific details). You then can access file data, or information (including children) of the directory selected. This API opens up potential functionality the web has been lacking. Still, security has been of utmost concern when designing the API, and access to file/directory data is disallowed unless the user specifically permits it (note that this is not the case with the [Origin private file system](#origin_private_file_system), because it is not visible to the user).

> [!NOTE]
> The different exceptions that can be thrown when using the features of this API are listed on relevant pages as defined in the spec. However, the situation is made more complex by the interaction of the API and the underlying operating system. A proposal has been made to [list the error mappings in the spec](https://github.com/whatwg/fs/issues/57), which includes useful related information.

> [!NOTE]
> Objects based on `FileSystemHandle` can also be serialized into an `IndexedDB` database instance, or transferred via `postMessage()`.

### Origin private file system

The origin private file system (OPFS) is a storage endpoint provided as part of the File System API, which is private to the origin of the page and not visible to the user like the regular file system. It provides access to a special kind of file that is highly optimized for performance and offers in-place write access to its content.

The following are some possible use cases:

- Apps with persistent uploader
  - When a file or directory is selected for upload, you can copy the file into a local sandbox and upload a chunk at a time.
  - The app can restart uploads after an interruption, such as the browser being closed or crashing, connectivity getting interrupted, or the computer getting shut down.

- Video game or other apps with lots of media assets
  - The app downloads one or several large tarballs and expands them locally into a directory structure.
  - The app pre-fetches assets in the background, so the user can go to the next task or game level without waiting for a download.

- Audio or photo editor with offline access or local cache (great for performance and speed)
  - The app can write to files in place (for example, overwriting just the ID3/EXIF tags and not the entire file).

- Offline video viewer
  - The app can download large files (>1GB) for later viewing.
  - The app can access partially downloaded files (so that you can watch the first chapter of your DVD, even if the app is still downloading the rest of the content or if the app didn't complete the download because you had to run to catch a train).

- Offline web mail client
  - The client downloads attachments and stores them locally.
  - The client caches attachments for later upload.

Read our [Origin private file system](https://developer.mozilla.org/en-US/docs/Web/API/File_System_API/Origin_private_file_system) for instructions on how to use it.

### Saving files

- In the case of the asynchronous handles, use the `FileSystemWritableFileStream` interface. Once the data you'd like to save is in a format of `Blob`, `String` object, string literal or `buffer`, you can open a stream and save the data to a file. This can be the existing file or a new file.
- In the case of the synchronous `FileSystemSyncAccessHandle`, you write changes to a file using the `write()` method. You can optionally also call `flush()` if you need the changes committed to disk at a specific time (otherwise you can leave the underlying operating system to handle this when it sees fit, which should be OK in most cases).

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/API/File_System_API. Licence: CC BY-SA 2.5, code examples CC0.
