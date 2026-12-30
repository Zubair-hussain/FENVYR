# StorageManager

The **`StorageManager`** interface of the [Storage API](https://developer.mozilla.org/en-US/docs/Web/API/Storage_API) provides an interface for managing persistence permissions and estimating available storage. You can get a reference to this interface using either `navigator.storage` or `WorkerNavigator.storage`.

## Instance methods

- `StorageManager.estimate()`
  - : Returns a `Promise` that resolves to an object containing usage and quota numbers for your origin.
- `StorageManager.getDirectory()`
  - : Used to obtain a reference to a `FileSystemDirectoryHandle` object allowing access to a directory and its contents, stored in the [origin private file system](https://developer.mozilla.org/en-US/docs/Web/API/File_System_API/Origin_private_file_system). Returns a `Promise` that fulfills with a `FileSystemDirectoryHandle` object.
- `StorageManager.persist()`
  - : Returns a `Promise` that resolves to `true` if the user agent is able to persist your site's storage.
- `StorageManager.persisted()`
  - : Returns a `Promise` that resolves to `true` if persistence has already been granted for your site's storage.

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/API/StorageManager. Licence: CC BY-SA 2.5, code examples CC0.
