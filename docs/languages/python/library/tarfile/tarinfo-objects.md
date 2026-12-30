# tarfile --- Read and write tar archive files: TarInfo Objects

A `TarInfo` object represents one member in a `TarFile`. Aside
from storing all required attributes of a file (like file type, size, time,
permissions, owner etc.), it provides some useful methods to determine its type.
It does *not* contain the file's data itself.

`TarInfo` objects are returned by `TarFile`'s methods
`TarFile.getmember`, `TarFile.getmembers` and
`TarFile.gettarinfo`.

Modifying the objects returned by `TarFile.getmember` or
`TarFile.getmembers` will affect all subsequent
operations on the archive.
For cases where this is unwanted, you can use `copy.copy()` or
call the `TarInfo.replace` method to create a modified copy in one step.

Several attributes can be set to `None` to indicate that a piece of metadata
is unused or unknown.
Different `TarFile` methods handle `None` differently:

- The `TarFile.extract` or `TarFile.extractall` methods will
  ignore the corresponding metadata, leaving it set to a default.
- `TarFile.addfile` will fail.
- `TarFile.list` will print a placeholder string.

**`TarInfo(name="")`**

   Create a `TarInfo` object.

**`TarInfo.frombuf(buf, encoding, errors)`**

   Create and return a `TarInfo` object from string buffer *buf*.

   Raises `HeaderError` if the buffer is invalid.

**`TarInfo.fromtarfile(tarfile)`**

   Read the next member from the `TarFile` object *tarfile* and return it as
   a `TarInfo` object.

**`TarInfo.tobuf(format=DEFAULT_FORMAT, encoding=ENCODING, errors='surrogateescape')`**

   Create a string buffer from a `TarInfo` object. For information on the
   arguments see the constructor of the `TarFile` class.

   Changed in version 3.2
      Use `'surrogateescape'` as the default for the *errors* argument.

A `TarInfo` object has the following public data attributes:

**`TarInfo.name`**

   :type: str

   Name of the archive member.

**`TarInfo.size`**

   :type: int

   Size in bytes.

**`TarInfo.mtime`**

   :type: int | float

   Time of last modification in seconds since the `epoch`,
   as in `os.stat_result.st_mtime`.

   Changed in version 3.12

      Can be set to `None` for `TarFile.extract` and
      `TarFile.extractall`, causing extraction to skip applying this
      attribute.

**`TarInfo.mode`**

   :type: int

   Permission bits, as for `os.chmod`.

   Changed in version 3.12

      Can be set to `None` for `TarFile.extract` and
      `TarFile.extractall`, causing extraction to skip applying this
      attribute.

**`TarInfo.type`**

   File type.  *type* is usually one of these constants: `REGTYPE`,
   `AREGTYPE`, `LNKTYPE`, `SYMTYPE`, `DIRTYPE`,
   `FIFOTYPE`, `CONTTYPE`, `CHRTYPE`, `BLKTYPE`,
   `GNUTYPE_SPARSE`.  To determine the type of a `TarInfo` object
   more conveniently, use the `is*()` methods below.

**`TarInfo.linkname`**

   :type: str

   Name of the target file name, which is only present in `TarInfo` objects
   of type `LNKTYPE` and `SYMTYPE`.

   For symbolic links (`SYMTYPE`), the *linkname* is relative to the directory
   that contains the link.
   For hard links (`LNKTYPE`), the *linkname* is relative to the root of
   the archive.

**`TarInfo.uid`**

   :type: int

   User ID of the user who originally stored this member.

   Changed in version 3.12

      Can be set to `None` for `TarFile.extract` and
      `TarFile.extractall`, causing extraction to skip applying this
      attribute.

**`TarInfo.gid`**

   :type: int

   Group ID of the user who originally stored this member.

   Changed in version 3.12

      Can be set to `None` for `TarFile.extract` and
      `TarFile.extractall`, causing extraction to skip applying this
      attribute.

**`TarInfo.uname`**

   :type: str

   User name.

   Changed in version 3.12

      Can be set to `None` for `TarFile.extract` and
      `TarFile.extractall`, causing extraction to skip applying this
      attribute.

**`TarInfo.gname`**

   :type: str

   Group name.

   Changed in version 3.12

      Can be set to `None` for `TarFile.extract` and
      `TarFile.extractall`, causing extraction to skip applying this
      attribute.

**`TarInfo.chksum`**

   :type: int

   Header checksum.

**`TarInfo.devmajor`**

   :type: int

   Device major number.

**`TarInfo.devminor`**

   :type: int

   Device minor number.

**`TarInfo.offset`**

   :type: int

   The tar header starts here.

**`TarInfo.offset_data`**

   :type: int

   The file's data starts here.

**`TarInfo.sparse`**

   Sparse member information.

**`TarInfo.pax_headers`**

   :type: dict

   A dictionary containing key-value pairs of an associated pax extended header.

**`TarInfo.replace(name=..., mtime=..., mode=..., linkname=..., \`**

                            uid=..., gid=..., uname=..., gname=..., \
                            deep=True)

   New in version 3.12

   Return a *new* copy of the `TarInfo` object with the given attributes
   changed. For example, to return a `TarInfo` with the group name set to
   `'staff'`, use:

```python
new_tarinfo = old_tarinfo.replace(gname='staff')
```

   By default, a deep copy is made.
   If *deep* is false, the copy is shallow, i.e. `pax_headers`
   and any custom attributes are shared with the original `TarInfo` object.

   This method is also used by `copy.replace`.

   Changed in version 3.16
      Added support for `copy.replace`.

A `TarInfo` object also provides some convenient query methods:

**`TarInfo.isfile()`**

   Return `True` if the `TarInfo` object is a regular file.

**`TarInfo.isreg()`**

   Same as `isfile`.

**`TarInfo.isdir()`**

   Return `True` if it is a directory.

**`TarInfo.issym()`**

   Return `True` if it is a symbolic link.

**`TarInfo.islnk()`**

   Return `True` if it is a hard link.

**`TarInfo.ischr()`**

   Return `True` if it is a character device.

**`TarInfo.isblk()`**

   Return `True` if it is a block device.

**`TarInfo.isfifo()`**

   Return `True` if it is a FIFO.

**`TarInfo.isdev()`**

   Return `True` if it is one of character device, block device or FIFO.

---
Source: Python documentation, https://docs.python.org/3/library/tarfile.html. Licence: PSF License 2, examples 0BSD.
