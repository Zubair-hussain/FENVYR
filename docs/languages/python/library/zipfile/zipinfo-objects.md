# zipfile --- Work with ZIP archives: ZipInfo objects

Instances of the `ZipInfo` class are returned by the `.getinfo` and
`.infolist` methods of `ZipFile` objects.  Each object stores
information about a single member of the ZIP archive.

There is one classmethod to make a `ZipInfo` instance for a filesystem
file:

**`ZipInfo.from_file(filename, arcname=None, *, \`**

                                   strict_timestamps=True)

   Construct a `ZipInfo` instance for a file on the filesystem, in
   preparation for adding it to a zip file.

   *filename* should be the path to a file or directory on the filesystem.

   If *arcname* is specified, it is used as the name within the archive.
   If *arcname* is not specified, the name will be the same as *filename*, but
   with any drive letter and leading path separators removed.

   The *strict_timestamps* argument, when set to `False`, allows to
   zip files older than 1980-01-01 at the cost of setting the
   timestamp to 1980-01-01.
   Similar behavior occurs with files newer than 2107-12-31,
   the timestamp is also set to the limit.

   New in version 3.6

   Changed in version 3.6.2
      The *filename* parameter accepts a `path-like object`.

   Changed in version 3.8
      Added the *strict_timestamps* keyword-only parameter.

Instances have the following methods and attributes:

**`ZipInfo.is_dir()`**

   Return `True` if this archive member is a directory.

   This uses the entry's name: directories should always end with `/`.

   New in version 3.6

**`ZipInfo.filename`**

   Name of the file in the archive.

**`ZipInfo.date_time`**

   The time and date of the last modification to the archive member.  This is a
   tuple of six values representing the "last [modified] file time" and "last [modified] file date"
   fields from the ZIP file's central directory.

   The tuple contains:

   +-------+--------------------------+
   | Index | Value                    |
   +=======+==========================+
   | `0` | Year (>= 1980)           |
   +-------+--------------------------+
   | `1` | Month (one-based)        |
   +-------+--------------------------+
   | `2` | Day of month (one-based) |
   +-------+--------------------------+
   | `3` | Hours (zero-based)       |
   +-------+--------------------------+
   | `4` | Minutes (zero-based)     |
   +-------+--------------------------+
   | `5` | Seconds (zero-based)     |
   +-------+--------------------------+

   **Note:**

      The ZIP format supports multiple timestamp fields in different locations
      (central directory, extra fields for NTFS/UNIX systems, etc.). This attribute
      specifically returns the timestamp from the central directory. The central
      directory timestamp format in ZIP files does not support timestamps before
      1980. While some extra field formats (such as UNIX timestamps) can represent
      earlier dates, this attribute only returns the central directory timestamp.

      The central directory timestamp is interpreted as representing local
      time, rather than UTC time, to match the behavior of other zip tools.

**`ZipInfo.compress_type`**

   Type of compression for the archive member.

**`ZipInfo.comment`**

   Comment for the individual archive member as a `bytes` object.

**`ZipInfo.extra`**

   Expansion field data.  The PKZIP Application Note contains
   some comments on the internal structure of the data contained in this
   `bytes` object.

**`ZipInfo.create_system`**

   System which created ZIP archive.

**`ZipInfo.create_version`**

   PKZIP version which created ZIP archive.

**`ZipInfo.extract_version`**

   PKZIP version needed to extract archive.

**`ZipInfo.reserved`**

   Must be zero.

**`ZipInfo.flag_bits`**

   ZIP flag bits.

**`ZipInfo.volume`**

   Volume number of file header.

**`ZipInfo.internal_attr`**

   Internal attributes.

**`ZipInfo.external_attr`**

   External file attributes.

**`ZipInfo.header_offset`**

   Byte offset to the file header.

**`ZipInfo.CRC`**

   CRC-32 of the uncompressed file.

**`ZipInfo.compress_size`**

   Size of the compressed data.

**`ZipInfo.file_size`**

   Size of the uncompressed file.

---
Source: Python documentation, https://docs.python.org/3/library/zipfile.html. Licence: PSF License 2, examples 0BSD.
