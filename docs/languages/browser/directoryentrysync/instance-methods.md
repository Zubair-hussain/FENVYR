# DirectoryEntrySync: Instance methods

### createReader()

Creates a new `DirectoryReaderSync` to read entries from this directory.

#### Syntax

```js
createReader()
```

##### Parameters

None.

##### Return value

A [`DirectoryReaderSync`](https://developer.mozilla.org/en-US/docs/Web/API/DirectoryReaderSync) object represents a directory in a file system.

##### Exceptions

This method can raise a `DOMException` with the following codes:

| Exception       | Description                                                                                |
| --------------- | ------------------------------------------------------------------------------------------ |
| `NOT_FOUND_ERR` | The directory does not exist.                                                              |
| `SECURITY_ERR`  | The browser determined that it was not safe to look up the metadata. [ todo: Explain why ] |

### getFile()

Depending on how you've set the `options` parameter, the method either creates a file or looks up an existing file.

#### Syntax

```js
getFile(path)
getFile(path, options)
```

##### Parameters

- `path`
  - : Either an absolute path or a relative path from the directory to the file to be looked up or created. You cannot create a file whose immediate parent does not exist. Create the parent directory first.
- `options`
  - : (optional) An object literal describing the behavior of the method. If the file does not exist, it is created.

<table class="no-markdown">
  <thead>
    <tr>
      <th scope="col">Object literal</th>
      <th scope="col">Condition</th>
      <th scope="col">Result</th>
    </tr>
    <tr>
      <td><code>create: true</code><br /><code>exclusive: true</code></td>
      <td>Path already exists</td>
      <td>An error is thrown.</td>
    </tr>
  </thead>
  <tbody>
    <tr>
      <td><code>create: true</code><br /><code>exclusive: false</code></td>
      <td>Path doesn't exist and no other error occurs</td>
      <td>A file is created. If a file already exists, no error is thrown.</td>
    </tr>
    <tr>
      <td>
        <code>create: false</code><br />(<code>exclusive</code> is ignored)
      </td>
      <td>Path exists</td>
      <td>The file is returned.</td>
    </tr>
    <tr>
      <td>
        <code>create: false</code><br />(<code>exclusive</code> is ignored)
      </td>
      <td>Path doesn't exist</td>
      <td>An error is thrown.</td>
    </tr>
    <tr>
      <td>
        <code>create: false</code><br />(<code>exclusive</code> is ignored)
      </td>
      <td>Path exists, but is a directory</td>
      <td>An error is thrown.</td>
    </tr>
  </tbody>
</table>

##### Return value

A [`FileEntrySync`](https://developer.mozilla.org/en-US/docs/Web/API/FileEntrySync) object representing a file in a file system.

##### Exceptions

This method can raise a `DOMException` with the following codes:

| Exception                     | Description                                                                                               |
| ----------------------------- | --------------------------------------------------------------------------------------------------------- |
| `ENCODING_ERR`                | The path supplied is invalid.                                                                             |
| `NOT_FOUND_ERR`               | The path was structurally correct, but refers to a resource that does not exist.                          |
| `NO_MODIFICATION_ALLOWED_ERR` | This is a permission issue. The target directory or file is not writable.                                 |
| `PATH_EXISTS_ERR`             | The file already exists. You cannot create another one with the same path.                                |
| `QUOTA_EXCEEDED_ERROR`        | The operation would cause the application to exceed its storage quota.                                    |
| `SECURITY_ERR`                | The application does not have permission to access the element referred to by path. [ todo: Explain why ] |
| `TYPE_MISMATCH_ERR`           | The path supplied exists, but it is not a directory.                                                      |

### getDirectory()

Creates or looks up a directory. The method is similar to `getFile()` with DirectoryEntrySync being passed.

#### Syntax

```js
getDirectory(path)
getDirectory(path, options)
```

##### Parameters

- `path`
  - : Either an absolute path or a relative path from the directory to the file to be looked up or created. You cannot create a file whose immediate parent does not exist. Create the parent directory first.
- `options`
  - : (optional) An object literal describing the behavior of the method if the file does not exist.

<table class="no-markdown">
  <thead>
    <tr>
      <th scope="col">Object literal</th>
      <th scope="col">Condition</th>
      <th scope="col">Result</th>
    </tr>
    <tr>
      <td><code>create: true</code><br /><code>exclusive: true</code></td>
      <td>Path already exists</td>
      <td>An error is thrown.</td>
    </tr>
  </thead>
  <tbody>
    <tr>
      <td><code>create: true</code><br /><code>exclusive: false</code></td>
      <td>Path doesn't exist and no other error occurs</td>
      <td>
        A directory is created. If a file already exists, no error is thrown.
      </td>
    </tr>
    <tr>
      <td>
        <code>create: false</code><br />(<code>exclusive</code> is ignored)
      </td>
      <td>Path exists</td>
      <td>The directory is returned.</td>
    </tr>
    <tr>
      <td>
        <code>create: false</code><br />(<code>exclusive</code> is ignored)
      </td>
      <td>Path doesn't exist</td>
      <td>An error is thrown.</td>
    </tr>
    <tr>
      <td>
        <code>create: false</code><br />(<code>exclusive</code> is ignored)
      </td>
      <td>Path exists, but is a directory</td>
      <td>An error is thrown.</td>
    </tr>
  </tbody>
</table>

##### Return value

A [`DirectoryEntrySync`](https://developer.mozilla.org/en-US/docs/Web/API/DirectoryReaderSync) object representing a directory in a file system.

##### Exceptions

This method can raise a `DOMException` with the following codes:

| Exception                     | Description                                                                                               |
| ----------------------------- | --------------------------------------------------------------------------------------------------------- |
| `ENCODING_ERR`                | The path supplied is invalid.                                                                             |
| `NOT_FOUND_ERR`               | The path was structurally correct, but refers to a resource that does not exist.                          |
| `NO_MODIFICATION_ALLOWED_ERR` | This is a permission issue. The target directory or file is not writable.                                 |
| `PATH_EXISTS_ERR`             | The file already exists. You cannot create another one with the same path.                                |
| `QUOTA_EXCEEDED_ERROR`        | The operation would cause the application to exceed its storage quota.                                    |
| `SECURITY_ERR`                | The application does not have permission to access the element referred to by path. [ todo: Explain why ] |
| `TYPE_MISMATCH_ERR`           | The path supplied exists, but it is not a directory.                                                      |

### removeRecursively()

Deletes a directory and all of its contents. You cannot delete the root directory of a file system.

If you delete a directory that contains a file that cannot be removed or if an error occurs while the deletion is in progress, some of the contents might not be deleted. Catch these cases with error callbacks and retry the deletion.

#### Syntax

```js
removeRecursively()
```

##### Parameters

None.

##### Return value

`undefined`

##### Exceptions

This method can raise a `DOMException` with the following codes:

<table class="no-markdown">
  <thead>
    <tr>
      <th scope="col">Exception</th>
      <th scope="col">Description</th>
    </tr>
    <tr>
      <td><code>NOT_FOUND_ERR</code></td>
      <td>The target directory does not exist.</td>
    </tr>
  </thead>
  <tbody>
    <tr>
      <td><code>INVALID_STATE_ERR</code></td>
      <td>
        This directory is not longer valid for some reason other than being
        deleted.
        <p>[todo: Explain more ]</p>
      </td>
    </tr>
    <tr>
      <td><code>NO_MODIFICATION_ALLOWED_ERR</code></td>
      <td>
        One of the following is not writable: the directory, its parent
        directory, and some of the content in the directory.
      </td>
    </tr>
    <tr>
      <td><code>SECURITY_ERR</code></td>
      <td>
        The application does not have permission to access the target directory,
        its parent, or some of its contents.
      </td>
    </tr>
  </tbody>
</table>

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/API/DirectoryEntrySync. Licence: CC BY-SA 2.5, code examples CC0.
