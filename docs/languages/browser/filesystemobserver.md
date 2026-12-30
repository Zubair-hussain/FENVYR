# FileSystemObserver

> This is experimental.
> This is not standard.

The **`FileSystemObserver`** interface of the `File System API` provides a mechanism to observe changes to the user-observable file system and the [Origin Private File System](https://developer.mozilla.org/en-US/docs/Web/API/File_System_API/Origin_private_file_system) (OPFS). This means web applications don't have to poll the file system to find changes in the files or folder structure, which can be time-consuming and wasteful.

## Constructor

- `FileSystemObserver()` (experimental) (not standard)
  - : Creates a new `FileSystemObserver` object instance.

## Instance methods

- `disconnect()` (experimental) (not standard)
  - : Stop observing the filesystem.
- `observe()` (experimental) (not standard)
  - : Start observing changes to a given file or directory.

## Examples

> [!NOTE]
> For a complete working example, check out [File System Observer Demo](https://mdn.github.io/dom-examples/file-system-api/filesystemobserver/) ([source code](https://github.com/mdn/dom-examples/tree/main/file-system-api/filesystemobserver)).

### Initialize a `FileSystemObserver`

Before you can start observing file or directory changes, you need to initialize a `FileSystemObserver` to handle the observations. This is done using the `FileSystemObserver()` constructor, which takes a callback function as an argument:

```js
const observer = new FileSystemObserver(callback);
```

The [callback function](https://developer.mozilla.org/en-US/docs/Web/API/FileSystemObserver/FileSystemObserver#callback) body can be specified to return and process file change observations in any way you want:

```js
const callback = (records, observer) => {
  for (const record of records) {
    console.log("Change detected:", record);
    const reportContent = `Change observed to ${record.changedHandle.kind} ${record.changedHandle.name}. Type: ${record.type}.`;
    sendReport(reportContent); // Some kind of user-defined reporting function
  }

  observer.disconnect();
};
```

### Observe a file or directory

Once a `FileSystemObserver` instance is available, you can start observing changes to a file system entry by calling the `FileSystemObserver.observe()` method.

You can observe a file or directory in the user-observable file system or the [Origin Private File System](https://developer.mozilla.org/en-US/docs/Web/API/File_System_API/Origin_private_file_system) (OPFS) by passing a `FileSystemFileHandle` or `FileSystemDirectoryHandle` to `observe()`. Instances of these objects can be returned, for example, when asking the user to select a file or directory using `Window.showSaveFilePicker()` or `Window.showDirectoryPicker()`:

```js
// Observe a file
async function observeFile() {
  const fileHandle = await window.showSaveFilePicker();

  await observer.observe(fileHandle);
}

// Observe a directory
async function observeDirectory() {
  const directoryHandle = await window.showDirectoryPicker();

  await observer.observe(directoryHandle);
}
```

You can also observe changes to the OPFS by passing a `FileSystemSyncAccessHandle` to `observe()`:

```js
// Observe an OPFS file system entry
async function observeOPFSFile() {
  const root = await navigator.storage.getDirectory();
  const draftHandle = await root.getFileHandle("draft.txt", { create: true });
  const syncHandle = await draftHandle.createSyncAccessHandle();

  await observer.observe(syncHandle);
}
```

### Stop observing the file system

When you want to stop observing changes to the file system entry, you can call `FileSystemObserver.disconnect()`:

```js
observer.disconnect();
```

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/API/FileSystemObserver. Licence: CC BY-SA 2.5, code examples CC0.
