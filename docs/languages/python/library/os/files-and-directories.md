# os --- Miscellaneous operating system interfaces: Files and Directories

On some Unix platforms, many of these functions support one or more of these
features:

* **specifying a file descriptor:**
  Normally the *path* argument provided to functions in the `os` module
  must be a string specifying a file path.  However, some functions now
  alternatively accept an open file descriptor for their *path* argument.
  The function will then operate on the file referred to by the descriptor.
  For POSIX systems, Python will call the variant of the function prefixed
  with `f` (e.g. call `fchdir` instead of `chdir`).

  You can check whether or not *path* can be specified as a file descriptor
  for a particular function on your platform using `os.supports_fd`.
  If this functionality is unavailable, using it will raise a
  `NotImplementedError`.

  If the function also supports *dir_fd* or *follow_symlinks* arguments, it's
  an error to specify one of those when supplying *path* as a file descriptor.

* **paths relative to directory descriptors:** If *dir_fd* is not `None`, it
  should be a file descriptor referring to a directory, and the path to operate
  on should be relative; path will then be relative to that directory.  If the
  path is absolute, *dir_fd* is ignored.  For POSIX systems, Python will call
  the variant of the function with an `at` suffix and possibly prefixed with
  `f` (e.g. call `faccessat` instead of `access`).

  You can check whether or not *dir_fd* is supported for a particular function
  on your platform using `os.supports_dir_fd`.  If it's unavailable,
  using it will raise a `NotImplementedError`.

* **not following symlinks:** If *follow_symlinks* is
  `False`, and the last element of the path to operate on is a symbolic link,
  the function will operate on the symbolic link itself rather than the file
  pointed to by the link.  For POSIX systems, Python will call the `l...`
  variant of the function.

  You can check whether or not *follow_symlinks* is supported for a particular
  function on your platform using `os.supports_follow_symlinks`.
  If it's unavailable, using it will raise a `NotImplementedError`.

**`access(path, mode, *, dir_fd=None, effective_ids=False, follow_symlinks=True)`**

   Use the real uid/gid to test for access to *path*.  Note that most operations
   will use the effective uid/gid, therefore this routine can be used in a
   suid/sgid environment to test if the invoking user has the specified access to
   *path*.  *mode* should be `F_OK` to test the existence of *path*, or it
   can be the inclusive OR of one or more of `R_OK`, `W_OK`, and
   `X_OK` to test permissions.  Return `True` if access is allowed,
   `False` if not. See the Unix man page `access(2)` for more
   information.

   This function can support specifying `paths relative to directory
   descriptors` and `not following symlinks`.

   If *effective_ids* is `True`, `access` will perform its access
   checks using the effective uid/gid instead of the real uid/gid.
   *effective_ids* may not be supported on your platform; you can check whether
   or not it is available using `os.supports_effective_ids`.  If it is
   unavailable, using it will raise a `NotImplementedError`.

   **Note:**

      Using `access` to check if a user is authorized to e.g. open a file
      before actually doing so using `open` creates a security hole,
      because the user might exploit the short time interval between checking
      and opening the file to manipulate it. It's preferable to use `EAFP`
      techniques. For example:

```python
if os.access("myfile", os.R_OK):
    with open("myfile") as fp:
        return fp.read()
return "some default data"
```

      is better written as:

```python
try:
    fp = open("myfile")
except PermissionError:
    return "some default data"
else:
    with fp:
        return fp.read()
```

   **Note:**

      I/O operations may fail even when `access` indicates that they would
      succeed, particularly for operations on network filesystems which may have
      permissions semantics beyond the usual POSIX permission-bit model.

   Changed in version 3.3
      Added the *dir_fd*, *effective_ids*, and *follow_symlinks* parameters.

   Changed in version 3.6
      Accepts a `path-like object`.

**`F_OK`**

          R_OK
          W_OK
          X_OK

   Values to pass as the *mode* parameter of `access` to test the
   existence, readability, writability and executability of *path*,
   respectively.

**`chdir(path)`**

   Change the current working directory to *path*.

   This function can support `specifying a file descriptor`.  The
   descriptor must refer to an opened directory, not an open file.

   This function can raise `OSError` and subclasses such as
   `FileNotFoundError`, `PermissionError`, and `NotADirectoryError`.

   **See also:**

      The `contextlib.chdir` context manager, which changes the current
      working directory on entering and restores the previous one on exit.

   Changed in version 3.3
      Added support for specifying *path* as a file descriptor
      on some platforms.

   Changed in version 3.6
      Accepts a `path-like object`.

**`chflags(path, flags, *, follow_symlinks=True)`**

   Set the flags of *path* to the numeric *flags*. *flags* may take a combination
   (bitwise OR) of the following values (as defined in the `stat` module):

   * `stat.UF_NODUMP`
   * `stat.UF_IMMUTABLE`
   * `stat.UF_APPEND`
   * `stat.UF_OPAQUE`
   * `stat.UF_NOUNLINK`
   * `stat.UF_COMPRESSED`
   * `stat.UF_HIDDEN`
   * `stat.SF_ARCHIVED`
   * `stat.SF_IMMUTABLE`
   * `stat.SF_APPEND`
   * `stat.SF_NOUNLINK`
   * `stat.SF_SNAPSHOT`

   This function can support `not following symlinks`.

   Changed in version 3.3
      Added the *follow_symlinks* parameter.

   Changed in version 3.6
      Accepts a `path-like object`.

**`chmod(path, mode, *, dir_fd=None, follow_symlinks=True)`**

   Change the mode of *path* to the numeric *mode*. *mode* may take one of the
   following values (as defined in the `stat` module) or bitwise ORed
   combinations of them:

   * `stat.S_ISUID`
   * `stat.S_ISGID`
   * `stat.S_ENFMT`
   * `stat.S_ISVTX`
   * `stat.S_IREAD`
   * `stat.S_IWRITE`
   * `stat.S_IEXEC`
   * `stat.S_IRWXU`
   * `stat.S_IRUSR`
   * `stat.S_IWUSR`
   * `stat.S_IXUSR`
   * `stat.S_IRWXG`
   * `stat.S_IRGRP`
   * `stat.S_IWGRP`
   * `stat.S_IXGRP`
   * `stat.S_IRWXO`
   * `stat.S_IROTH`
   * `stat.S_IWOTH`
   * `stat.S_IXOTH`

   This function can support `specifying a file descriptor`,
   `paths relative to directory descriptors` and `not
   following symlinks`.

   **Note:**

      Although Windows supports `chmod`, you can only set the file's
      read-only flag with it (via the `stat.S_IWRITE` and `stat.S_IREAD`
      constants or a corresponding integer value).  All other bits are ignored.
      The default value of *follow_symlinks* is `False` on Windows.

      The function is limited on WASI, see `wasm-availability` for more
      information.

   Changed in version 3.3
      Added support for specifying *path* as an open file descriptor,
      and the *dir_fd* and *follow_symlinks* arguments.

   Changed in version 3.6
      Accepts a `path-like object`.

   Changed in version 3.13
      Added support for a file descriptor and the *follow_symlinks* argument
      on Windows.

**`chown(path, uid, gid, *, dir_fd=None, follow_symlinks=True)`**

   Change the owner and group id of *path* to the numeric *uid* and *gid*.  To
   leave one of the ids unchanged, set it to -1.

   This function can support `specifying a file descriptor`,
   `paths relative to directory descriptors` and `not
   following symlinks`.

   See `shutil.chown` for a higher-level function that accepts names in
   addition to numeric ids.

   Changed in version 3.3
      Added support for specifying *path* as an open file descriptor,
      and the *dir_fd* and *follow_symlinks* arguments.

   Changed in version 3.6
      Supports a `path-like object`.

**`chroot(path)`**

   Change the root directory of the current process to *path*.

   Changed in version 3.6
      Accepts a `path-like object`.

   Changed in version 3.16
      Support for Android now exists.

**`fchdir(fd)`**

   Change the current working directory to the directory represented by the file
   descriptor *fd*.  The descriptor must refer to an opened directory, not an
   open file.  As of Python 3.3, this is equivalent to `os.chdir(fd)`.

**`getcwd()`**

   Return a string representing the current working directory.

**`getcwdb()`**

   Return a bytestring representing the current working directory.

   Changed in version 3.8
      The function now uses the UTF-8 encoding on Windows, rather than the ANSI
      code page: see `529` for the rationale. The function is no longer
      deprecated on Windows.

**`lchflags(path, flags)`**

   Set the flags of *path* to the numeric *flags*, like `chflags`, but do
   not follow symbolic links.  As of Python 3.3, this is equivalent to
   `os.chflags(path, flags, follow_symlinks=False)`.

   Changed in version 3.6
      Accepts a `path-like object`.

**`lchmod(path, mode)`**

   Change the mode of *path* to the numeric *mode*. If path is a symlink, this
   affects the symlink rather than the target.  See the docs for `chmod`
   for possible values of *mode*.  As of Python 3.3, this is equivalent to
   `os.chmod(path, mode, follow_symlinks=False)`.

   `lchmod()` is not part of POSIX, but Unix implementations may have it if
   changing the mode of symbolic links is supported.

   Changed in version 3.6
      Accepts a `path-like object`.

   Changed in version 3.13
      Added support on Windows.

**`lchown(path, uid, gid)`**

   Change the owner and group id of *path* to the numeric *uid* and *gid*.  This
   function will not follow symbolic links.  As of Python 3.3, this is equivalent
   to `os.chown(path, uid, gid, follow_symlinks=False)`.

   Changed in version 3.6
      Accepts a `path-like object`.

**`link(src, dst, *, src_dir_fd=None, dst_dir_fd=None, follow_symlinks=True)`**

   Create a hard link pointing to *src* named *dst*.

   This function can support specifying *src_dir_fd* and/or *dst_dir_fd* to
   supply `paths relative to directory descriptors`, and `not
   following symlinks`.
   The default value of *follow_symlinks* is `False` on Windows.

   Changed in version 3.2
      Added Windows support.

   Changed in version 3.3
      Added the *src_dir_fd*, *dst_dir_fd*, and *follow_symlinks* parameters.

   Changed in version 3.6
      Accepts a `path-like object` for *src* and *dst*.

**`listdir(path='.')`**

   Return a list containing the names of the entries in the directory given by
   *path*.  The list is in arbitrary order, and does not include the special
   entries `'.'` and `'..'` even if they are present in the directory.
   If a file is removed from or added to the directory during the call of
   this function, whether a name for that file be included is unspecified.

   *path* may be a `path-like object`.  If *path* is of type `bytes`
   (directly or indirectly through the `PathLike` interface),
   the filenames returned will also be of type `bytes`;
   in all other circumstances, they will be of type `str`.

   This function can also support `specifying a file descriptor`; the file descriptor must refer to a directory.

   **Note:**
      To encode `str` filenames to `bytes`, use `os.fsencode`.

   **See also:**

      The `scandir` function returns directory entries along with
      file attribute information, giving better performance for many
      common use cases.

   Changed in version 3.2
      The *path* parameter became optional.

   Changed in version 3.3
      Added support for specifying *path* as an open file descriptor.

   Changed in version 3.6
      Accepts a `path-like object`.

   Changed in version 3.15
      `os.listdir(-1)` now fails with `OSError(errno.EBADF)` rather than
      listing the current directory.

**`listdrives()`**

   Return a list containing the names of drives on a Windows system.

   A drive name typically looks like `'C:\\'`. Not every drive name
   will be associated with a volume, and some may be inaccessible for
   a variety of reasons, including permissions, network connectivity
   or missing media. This function does not test for access.

   May raise `OSError` if an error occurs collecting the drive
   names.

   New in version 3.12

**`listmounts(volume)`**

   Return a list containing the mount points for a volume on a Windows
   system.

   *volume* must be represented as a GUID path, like those returned by
   `os.listvolumes`. Volumes may be mounted in multiple locations
   or not at all. In the latter case, the list will be empty. Mount
   points that are not associated with a volume will not be returned by
   this function.

   The mount points return by this function will be absolute paths, and
   may be longer than the drive name.

   Raises `OSError` if the volume is not recognized or if an error
   occurs collecting the paths.

   New in version 3.12

**`listvolumes()`**

   Return a list containing the volumes in the system.

   Volumes are typically represented as a GUID path that looks like
   `\\?\Volume{xxxxxxxx-xxxx-xxxx-xxxx-xxxxxxxxxxxx}\`. Files can
   usually be accessed through a GUID path, permissions allowing.
   However, users are generally not familiar with them, and so the
   recommended use of this function is to retrieve mount points
   using `os.listmounts`.

   May raise `OSError` if an error occurs collecting the volumes.

   New in version 3.12

**`lstat(path, *, dir_fd=None)`**

   Perform the equivalent of an `lstat` system call on the given path.
   Similar to `os.stat`, but does not follow symbolic links. Return a
   `stat_result` object.

   On platforms that do not support symbolic links, this is an alias for
   `os.stat`.

   As of Python 3.3, this is equivalent to ``os.stat(path, dir_fd=dir_fd,
   follow_symlinks=False)``.

   This function can also support `paths relative to directory descriptors`.

   **See also:**

      The `.stat` function.

   Changed in version 3.2
      Added support for Windows 6.0 (Vista) symbolic links.

   Changed in version 3.3
      Added the *dir_fd* parameter.

   Changed in version 3.6
      Accepts a `path-like object`.

   Changed in version 3.8
      On Windows, now opens reparse points that represent another path
      (name surrogates), including symbolic links and directory junctions.
      Other kinds of reparse points are resolved by the operating system as
      for `os.stat`.

**`mkdir(path, mode=0o777, *, dir_fd=None)`**

   Create a directory named *path* with numeric mode *mode*.

   If the directory already exists, `FileExistsError` is raised. If a parent
   directory in the path does not exist, `FileNotFoundError` is raised.

   On some systems, *mode* is ignored.  Where it is used, the current umask
   value is first masked out.  If bits other than the last 9 (i.e. the last 3
   digits of the octal representation of the *mode*) are set, their meaning is
   platform-dependent.  On some platforms, they are ignored and you should call
   `chmod` explicitly to set them.

   On Windows, a *mode* of `0o700` is specifically handled to apply access
   control to the new directory such that only the current user and
   administrators have access. Other values of *mode* are ignored.

   This function can also support `paths relative to directory descriptors`.

   It is also possible to create temporary directories; see the
   `tempfile` module's `tempfile.mkdtemp` function.

   Changed in version 3.3
      Added the *dir_fd* parameter.

   Changed in version 3.6
      Accepts a `path-like object`.

   Changed in version 3.13
      Windows now handles a *mode* of `0o700`.

**`makedirs(name, mode=0o777, exist_ok=False, *, \`**

                       parent_mode=None)

   Recursive directory creation function.  Like `mkdir`, but makes all
   intermediate-level directories needed to contain the leaf directory.

   The *mode* parameter is passed to `mkdir` for creating the leaf
   directory; see `the mkdir() description` for how it
   is interpreted.  To set the file permission bits of any newly created parent
   directories you can set the umask before invoking `makedirs`.  The
   file permission bits of existing parent directories are not changed.

   If *exist_ok* is `False` (the default), a `FileExistsError` is
   raised if the target directory already exists.

   If *parent_mode* is not `None`, it is used as the mode for any
   newly-created, intermediate-level directories.  Like *mode*, it is
   combined with the process's umask value; see `the mkdir()
   description`.  Otherwise, intermediate directories are
   created with the default mode, which is also subject to the umask.

   **Note:**

      `makedirs` will become confused if the path elements to create
      include `pardir` (eg. ".." on UNIX systems).

   This function handles UNC paths correctly.

   Changed in version 3.2
      Added the *exist_ok* parameter.

   Changed in version 3.4.1

      Before Python 3.4.1, if *exist_ok* was `True` and the directory existed,
      `makedirs` would still raise an error if *mode* did not match the
      mode of the existing directory. Since this behavior was impossible to
      implement safely, it was removed in Python 3.4.1. See `21082`.

   Changed in version 3.6
      Accepts a `path-like object`.

   Changed in version 3.7
      The *mode* argument no longer affects the file permission bits of
      newly created intermediate-level directories.

   New in version 3.15
      The *parent_mode* parameter. To match the behavior from Python 3.6 and
      earlier (where *mode* was applied to all created directories), pass
      `parent_mode=mode`.

**`mkfifo(path, mode=0o666, *, dir_fd=None)`**

   Create a FIFO (a named pipe) named *path* with numeric mode *mode*.
   The current umask value is first masked out from the mode.

   This function can also support `paths relative to directory descriptors`.

   FIFOs are pipes that can be accessed like regular files.  FIFOs exist until they
   are deleted (for example with `os.unlink`). Generally, FIFOs are used as
   rendezvous between "client" and "server" type processes: the server opens the
   FIFO for reading, and the client opens it for writing.  Note that `mkfifo`
   doesn't open the FIFO --- it just creates the rendezvous point.

   Changed in version 3.3
      Added the *dir_fd* parameter.

   Changed in version 3.6
      Accepts a `path-like object`.

**`mknod(path, mode=0o600, device=0, *, dir_fd=None)`**

   Create a filesystem node (file, device special file or named pipe) named
   *path*. *mode* specifies both the permissions to use and the type of node
   to be created, being combined (bitwise OR) with one of `stat.S_IFREG`,
   `stat.S_IFCHR`, `stat.S_IFBLK`, and `stat.S_IFIFO`.
   For `stat.S_IFCHR` and `stat.S_IFBLK`, *device* defines the
   newly created device special file (probably using
   `os.makedev`), otherwise it is ignored.

   This function can also support `paths relative to directory descriptors`.

   Changed in version 3.3
      Added the *dir_fd* parameter.

   Changed in version 3.6
      Accepts a `path-like object`.

**`major(device, /)`**

   Extract the device major number from a raw device number (usually the
   `stat_result.st_dev` or `stat_result.st_rdev` field from `stat`).

**`minor(device, /)`**

   Extract the device minor number from a raw device number (usually the
   `stat_result.st_dev` or `stat_result.st_rdev` field from `stat`).

**`makedev(major, minor, /)`**

   Compose a raw device number from the major and minor device numbers.

**`NODEV`**

   Non-existent device.

   New in version 3.15

**`pathconf(path, name)`**

   Return system configuration information relevant to a named file. *name*
   specifies the configuration value to retrieve; it may be a string which is the
   name of a defined system value; these names are specified in a number of
   standards (POSIX.1, Unix 95, Unix 98, and others).  Some platforms define
   additional names as well.  The names known to the host operating system are
   given in the `pathconf_names` dictionary.  For configuration variables not
   included in that mapping, passing an integer for *name* is also accepted.

   If *name* is a string and is not known, `ValueError` is raised.  If a
   specific value for *name* is not supported by the host system, even if it is
   included in `pathconf_names`, an `OSError` is raised with
   `errno.EINVAL` for the error number.

   This function can support `specifying a file descriptor`.

   Changed in version 3.6
      Accepts a `path-like object`.

**`pathconf_names`**

   Dictionary mapping names accepted by `pathconf` and `fpathconf` to
   the integer values defined for those names by the host operating system.  This
   can be used to determine the set of names known to the system.

**`readlink(path, *, dir_fd=None)`**

   Return a string representing the path to which the symbolic link points.  The
   result may be either an absolute or relative pathname; if it is relative, it
   may be converted to an absolute pathname using
   `os.path.join(os.path.dirname(path), result)`.

   This function can also support `paths relative to directory descriptors`.

   On Linux, Android, macOS and iOS, *path* can also be a file descriptor referring
   to a symbolic link. In that case, *dir_fd* must be `None`.
   (On Linux and Android, such a file descriptor must be obtained through
   `os.open` with `os.O_RDONLY | os.O_PATH | os.O_NOFOLLOW`.
   On macOS and iOS, `os.open` must be called with
   `os.O_RDONLY | os.O_SYMLINK`.)
   On other operating systems, a `NotImplementedError` is raised if *path*
   is an integer.

   If the *path* is a string object (directly or indirectly through a
   `PathLike` interface) or a file descriptor, the result will be a
   string object, and the call may raise a UnicodeDecodeError. If the *path*
   is a bytes object (direct or indirectly), the result will be a bytes object.

   When trying to resolve a path that may contain links, use
   `os.path.realpath` to properly handle recursion and platform
   differences.

   Changed in version 3.2
      Added support for Windows 6.0 (Vista) symbolic links.

   Changed in version 3.3
      Added the *dir_fd* parameter.

   Changed in version 3.6
      Accepts a `path-like object` on Unix.

   Changed in version 3.8
      Accepts a `path-like object` and a bytes object on Windows.

      Added support for directory junctions, and changed to return the
      substitution path (which typically includes `\\?\` prefix) rather
      than the optional "print name" field that was previously returned.

   Changed in version 3.16
      Accepts file descriptors pointing to symbolic links as *path* on
      Linux, Android, macOS and iOS.

**`remove(path, *, dir_fd=None)`**

   Remove (delete) the file *path*.  If *path* is a directory, an
   `OSError` is raised.  Use `rmdir` to remove directories.
   If the file does not exist, a `FileNotFoundError` is raised.

   This function can support `paths relative to directory descriptors`.

   On Windows, attempting to remove a file that is in use may raise
   `PermissionError`; on Unix, the directory entry is removed but the
   storage allocated to the file is not made available until the original file
   is no longer in use.

   This function is semantically identical to `unlink`.

   Changed in version 3.3
      Added the *dir_fd* parameter.

   Changed in version 3.6
      Accepts a `path-like object`.

**`removedirs(name)`**

   Remove directories recursively.  Works like `rmdir` except that, if the
   leaf directory is successfully removed, `removedirs`  tries to
   successively remove every parent directory mentioned in  *path* until an error
   is raised (which is ignored, because it generally means that a parent directory
   is not empty). For example, `os.removedirs('foo/bar/baz')` will first remove
   the directory `'foo/bar/baz'`, and then remove `'foo/bar'` and `'foo'` if
   they are empty. Raises `OSError` if the leaf directory could not be
   successfully removed.

   Changed in version 3.6
      Accepts a `path-like object`.

**`rename(src, dst, *, src_dir_fd=None, dst_dir_fd=None)`**

   Rename the file or directory *src* to *dst*. If *dst* exists, the operation
   will fail with an `OSError` subclass in a number of cases:

   On Windows, if *dst* exists a `FileExistsError` is always raised.
   The operation may fail if *src* and *dst* are on different filesystems. Use
   `shutil.move` to support moves to a different filesystem.

   On Unix, if *src* is a file and *dst* is a directory or vice-versa, an
   `IsADirectoryError` or a `NotADirectoryError` will be raised
   respectively.  If both are directories and *dst* is empty, *dst* will be
   silently replaced.  If *dst* is a non-empty directory, an `OSError`
   is raised. If both are files, *dst* will be replaced silently if the user
   has permission.  The operation may fail on some Unix flavors if *src* and
   *dst* are on different filesystems.  If successful, the renaming will be an
   atomic operation (this is a POSIX requirement).

   This function can support specifying *src_dir_fd* and/or *dst_dir_fd* to
   supply `paths relative to directory descriptors`.

   If you want cross-platform overwriting of the destination, use `replace`.

   Changed in version 3.3
      Added the *src_dir_fd* and *dst_dir_fd* parameters.

   Changed in version 3.6
      Accepts a `path-like object` for *src* and *dst*.

**`renames(old, new)`**

   Recursive directory or file renaming function. Works like `rename`, except
   creation of any intermediate directories needed to make the new pathname good is
   attempted first. After the rename, directories corresponding to rightmost path
   segments of the old name will be pruned away using `removedirs`.

   **Note:**

      This function can fail with the new directory structure made if you lack
      permissions needed to remove the leaf directory or file.

   Changed in version 3.6
      Accepts a `path-like object` for *old* and *new*.

**`replace(src, dst, *, src_dir_fd=None, dst_dir_fd=None)`**

   Rename the file or directory *src* to *dst*.  If *dst* is a non-empty directory,
   `OSError` will be raised.  If *dst* exists and is a file, it will
   be replaced silently if the user has permission.  The operation may fail
   if *src* and *dst* are on different filesystems.  If successful,
   the renaming will be an atomic operation (this is a POSIX requirement).

   This function can support specifying *src_dir_fd* and/or *dst_dir_fd* to
   supply `paths relative to directory descriptors`.

   New in version 3.3

   Changed in version 3.6
      Accepts a `path-like object` for *src* and *dst*.

**`rmdir(path, *, dir_fd=None)`**

   Remove (delete) the directory *path*.  If the directory does not exist or is
   not empty, a `FileNotFoundError` or an `OSError` is raised
   respectively.  In order to remove whole directory trees,
   `shutil.rmtree` can be used.

   This function can support `paths relative to directory descriptors`.

   Changed in version 3.3
      Added the *dir_fd* parameter.

   Changed in version 3.6
      Accepts a `path-like object`.

**`scandir(path='.')`**

   Return an iterator of `os.DirEntry` objects corresponding to the
   entries in the directory given by *path*. The entries are yielded in
   arbitrary order, and the special entries `'.'` and `'..'` are not
   included.  If a file is removed from or added to the directory after
   creating the iterator, whether an entry for that file be included is
   unspecified.

   Using `scandir` instead of `listdir` can significantly
   increase the performance of code that also needs file type or file
   attribute information, because `os.DirEntry` objects expose this
   information if the operating system provides it when scanning a directory.
   All `os.DirEntry` methods may perform a system call, but
   `os.DirEntry.is_dir` and `os.DirEntry.is_file` usually only
   require a system call for symbolic links; `os.DirEntry.stat`
   always requires a system call on Unix but only requires one for
   symbolic links on Windows.

   *path* may be a `path-like object`.  If *path* is of type `bytes`
   (directly or indirectly through the `PathLike` interface),
   the type of the `os.DirEntry.name` and `os.DirEntry.path`
   attributes of each `os.DirEntry` will be `bytes`; in all other
   circumstances, they will be of type `str`.

   This function can also support `specifying a file descriptor`; the file descriptor must refer to a directory.

   Sharing a `scandir` iterator between threads will not corrupt the
   iterator, but it is subject to `race conditions`:
   which entries each thread receives is unspecified, and closing the iterator
   while another thread is iterating ends that iteration early.

   The `scandir` iterator supports the `context manager` protocol
   and has the following method:

   **`scandir.close()`**

      Close the iterator and free acquired resources.

      This is called automatically when the iterator is `exhausted` or garbage
      collected, or when an error happens during iterating.  However it
      is advisable to call it explicitly or use the `with`
      statement.

      New in version 3.6

   The following example shows a simple use of `scandir` to display all
   the files (excluding directories) in the given *path* that don't start with
   `'.'`. The `entry.is_file()` call will generally not make an additional
   system call:

```python
with os.scandir(path) as it:
    for entry in it:
        if not entry.name.startswith('.') and entry.is_file():
            print(entry.name)
```

   **Note:**

      On Unix-based systems, `scandir` uses the system's
      [opendir()](https://pubs.opengroup.org/onlinepubs/009695399/functions/opendir.html)
      and
      [readdir()](https://pubs.opengroup.org/onlinepubs/009695399/functions/readdir_r.html)
      functions. On Windows, it uses the Win32
      [FindFirstFileW](https://msdn.microsoft.com/en-us/library/windows/desktop/aa364418(v=vs.85).aspx)
      and
      [FindNextFileW](https://msdn.microsoft.com/en-us/library/windows/desktop/aa364428(v=vs.85).aspx)
      functions.

   New in version 3.5

   Changed in version 3.6
      Added support for the `context manager` protocol and the
      `scandir.close` method.  If a `scandir` iterator is neither
      exhausted nor explicitly closed a `ResourceWarning` will be emitted
      in its destructor.

      The function accepts a `path-like object`.

   Changed in version 3.7
      Added support for `file descriptors` on Unix.

   Changed in version 3.15
      `os.scandir(-1)` now fails with `OSError(errno.EBADF)` rather than
      listing the current directory.

**`DirEntry`**

   Object yielded by `scandir` to expose the file path and other file
   attributes of a directory entry.

   `scandir` will provide as much of this information as possible without
   making additional system calls. When a `stat()` or `lstat()` system call
   is made, the `os.DirEntry` object will cache the result.

   `os.DirEntry` instances are not intended to be stored in long-lived data
   structures; if you know the file metadata has changed or if a long time has
   elapsed since calling `scandir`, call `os.stat(entry.path)` to fetch
   up-to-date information.

   Because the `os.DirEntry` methods can make operating system calls, they may
   also raise `OSError`. If you need very fine-grained
   control over errors, you can catch `OSError` when calling one of the
   `os.DirEntry` methods and handle as appropriate.

   To be directly usable as a `path-like object`, `os.DirEntry`
   implements the `PathLike` interface.

   `DirEntry` objects are `generic` over the type of the
   path (`str` or `bytes`).

   Attributes and methods on a `os.DirEntry` instance are as follows:

   **`name`**

      The entry's base filename, relative to the `scandir` *path*
      argument.

      The `name` attribute will be `bytes` if the `scandir`
      *path* argument is of type `bytes` and `str` otherwise.  Use
      `os.fsdecode` to decode byte filenames.

   **`path`**

      The entry's path name: equivalent to ``os.path.join(scandir_path,
      entry.name)`` where *scandir_path* is the original `scandir`
      *path* argument.  Apart from the filename, the path preserves the
      original `scandir` argument.  If the `scandir` *path*
      argument was relative, the `path` attribute is also relative.
      Changing the current working directory after creating the
      `scandir` iterator may cause later uses of `path` to resolve
      differently.  On some platforms, the constructed path may not be valid
      if the original `scandir` argument was usable for enumeration but
      not for joining with the entry name.  If the `scandir` *path*
      argument was a `file descriptor`, the `path`
      attribute is the same as the `name` attribute.

      The `path` attribute will be `bytes` if the `scandir`
      *path* argument is of type `bytes` and `str` otherwise.  Use
      `os.fsdecode` to decode byte filenames.

   **`inode()`**

      Return the inode number of the entry.

      The result is cached on the `os.DirEntry` object. Use
      `os.stat(entry.path, follow_symlinks=False).st_ino` to fetch up-to-date
      information.

      On the first, uncached call, a system call is required on Windows but
      not on Unix.

   **`is_dir(*, follow_symlinks=True)`**

      Return `True` if this entry is a directory or a symbolic link pointing
      to a directory; return `False` if the entry is or points to any other
      kind of file, or if it doesn't exist anymore.

      If *follow_symlinks* is `False`, return `True` only if this entry
      is a directory (without following symlinks); return `False` if the
      entry is any other kind of file or if it doesn't exist anymore.

      The result is cached on the `os.DirEntry` object, with a separate cache
      for *follow_symlinks* `True` and `False`. Call `os.stat` along
      with `stat.S_ISDIR` to fetch up-to-date information.

      On the first, uncached call, no system call is required in most cases.
      Specifically, for non-symlinks, neither Windows or Unix require a system
      call, except on certain Unix file systems, such as network file systems,
      that return `dirent.d_type == DT_UNKNOWN`. If the entry is a symlink,
      a system call will be required to follow the symlink unless
      *follow_symlinks* is `False`.

      This method can raise `OSError`, such as `PermissionError`,
      but `FileNotFoundError` is caught and not raised.

   **`is_file(*, follow_symlinks=True)`**

      Return `True` if this entry is a file or a symbolic link pointing to a
      file; return `False` if the entry is or points to a directory or other
      non-file entry, or if it doesn't exist anymore.

      If *follow_symlinks* is `False`, return `True` only if this entry
      is a file (without following symlinks); return `False` if the entry is
      a directory or other non-file entry, or if it doesn't exist anymore.

      The result is cached on the `os.DirEntry` object. Caching, system calls
      made, and exceptions raised are as per `os.DirEntry.is_dir`.

   **`is_symlink()`**

      Return `True` if this entry is a symbolic link (even if broken);
      return `False` if the entry points to a directory or any kind of file,
      or if it doesn't exist anymore.

      The result is cached on the `os.DirEntry` object. Call
      `os.path.islink` to fetch up-to-date information.

      On the first, uncached call, no system call is required in most cases.
      Specifically, neither Windows or Unix require a system call, except on
      certain Unix file systems, such as network file systems, that return
      `dirent.d_type == DT_UNKNOWN`.

      This method can raise `OSError`, such as `PermissionError`,
      but `FileNotFoundError` is caught and not raised.

   **`is_junction()`**

      Return `True` if this entry is a junction (even if broken);
      return `False` if the entry points to a regular directory, any kind
      of file, a symlink, or if it doesn't exist anymore.

      The result is cached on the `os.DirEntry` object. Call
      `os.path.isjunction` to fetch up-to-date information.

      New in version 3.12

   **`stat(*, follow_symlinks=True)`**

      Return a `stat_result` object for this entry. This method
      follows symbolic links by default; to stat a symbolic link add the
      `follow_symlinks=False` argument.

      On Unix, this method always requires a system call. On Windows, it
      only requires a system call if *follow_symlinks* is `True` and the
      entry is a reparse point (for example, a symbolic link or directory
      junction).

      On Windows, the `st_ino`, `st_dev` and `st_nlink` attributes of the
      `stat_result` are always set to zero. Call `os.stat` to
      get these attributes.

      The result is cached on the `os.DirEntry` object, with a separate cache
      for *follow_symlinks* `True` and `False`. Call `os.stat` to
      fetch up-to-date information.

   Note that there is a nice correspondence between several attributes
   and methods of `os.DirEntry` and of `pathlib.Path`.  In
   particular, the `name` attribute has the same
   meaning, as do the `is_dir()`, `is_file()`, `is_symlink()`,
   `is_junction()`, and `stat()` methods.

   New in version 3.5

   Changed in version 3.6
      Added support for the `os.PathLike` interface.  Added support
      for `bytes` paths on Windows.

   Changed in version 3.12
      The `st_ctime` attribute of a stat result is deprecated on Windows.
      The file creation time is properly available as `st_birthtime`, and
      in the future `st_ctime` may be changed to return zero or the
      metadata change time, if available.

**`stat(path, *, dir_fd=None, follow_symlinks=True)`**

   Get the status of a file or a file descriptor. Perform the equivalent of a
   `stat` system call on the given path. *path* may be specified as
   either a string or bytes -- directly or indirectly through the `PathLike`
   interface -- or as an open file descriptor. Return a `stat_result`
   object.

   This function normally follows symlinks; to stat a symlink add the argument
   `follow_symlinks=False`, or use `lstat`.

   This function can support `specifying a file descriptor` and
   `not following symlinks`.

   On Windows, passing `follow_symlinks=False` will disable following all
   name-surrogate reparse points, which includes symlinks and directory
   junctions. Other types of reparse points that do not resemble links or that
   the operating system is unable to follow will be opened directly. When
   following a chain of multiple links, this may result in the original link
   being returned instead of the non-link that prevented full traversal. To
   obtain stat results for the final path in this case, use the
   `os.path.realpath` function to resolve the path name as far as
   possible and call `lstat` on the result. This does not apply to
   dangling symlinks or junction points, which will raise the usual exceptions.

   Example:

```python
>>> import os
>>> statinfo = os.stat('somefile.txt')
>>> statinfo
os.stat_result(st_mode=33188, st_ino=7876932, st_dev=234881026,
st_nlink=1, st_uid=501, st_gid=501, st_size=264, st_atime=1297230295,
st_mtime=1297230027, st_ctime=1297230027)
>>> statinfo.st_size
264
```

   **See also:**

      `fstat` and `lstat` functions.

   Changed in version 3.3
      Added the *dir_fd* and *follow_symlinks* parameters,
      specifying a file descriptor instead of a path.

   Changed in version 3.6
      Accepts a `path-like object`.

   Changed in version 3.8
      On Windows, all reparse points that can be resolved by the operating
      system are now followed, and passing `follow_symlinks=False`
      disables following all name surrogate reparse points. If the operating
      system reaches a reparse point that it is not able to follow, *stat* now
      returns the information for the original path as if
      `follow_symlinks=False` had been specified instead of raising an error.

**`stat_result`**

   Object whose attributes correspond roughly to the members of the
   `stat` structure. It is used for the result of `os.stat`,
   `os.fstat` and `os.lstat`.

   Attributes:

   **`st_mode`**

      File mode: file type and file mode bits (permissions).

   **`st_ino`**

      Platform dependent, but if non-zero, uniquely identifies the
      file for a given value of `st_dev`. Typically:

      * the inode number on Unix,
      * the [file index](https://msdn.microsoft.com/en-us/library/aa363788) on
        Windows

   **`st_dev`**

      Identifier of the device on which this file resides.

   **`st_nlink`**

      Number of hard links.

   **`st_uid`**

      User identifier of the file owner.

   **`st_gid`**

      Group identifier of the file owner.

   **`st_size`**

      Size of the file in bytes, if it is a regular file or a symbolic link.
      The size of a symbolic link is the length of the pathname it contains,
      without a terminating null byte.

   Timestamps:

   **`st_atime`**

      Time of most recent access expressed in seconds.

   **`st_mtime`**

      Time of most recent content modification expressed in seconds.

   **`st_ctime`**

      Time of most recent metadata change expressed in seconds.

      Changed in version 3.12
         `st_ctime` is deprecated on Windows. Use `st_birthtime` for
         the file creation time. In the future, `st_ctime` will contain
         the time of the most recent metadata change, as for other platforms.

   **`st_atime_ns`**

      Time of most recent access expressed in nanoseconds as an integer.

      New in version 3.3

   **`st_mtime_ns`**

      Time of most recent content modification expressed in nanoseconds as an
      integer.

      New in version 3.3

   **`st_ctime_ns`**

      Time of most recent metadata change expressed in nanoseconds as an
      integer.

      New in version 3.3

      Changed in version 3.12
         `st_ctime_ns` is deprecated on Windows. Use `st_birthtime_ns`
         for the file creation time. In the future, `st_ctime_ns` will contain
         the time of the most recent metadata change, as for other platforms.

   **`st_birthtime`**

      Time of file creation expressed in seconds. This attribute is not
      always available, and may raise `AttributeError`.

      Changed in version 3.12
         `st_birthtime` is now available on Windows.

   **`st_birthtime_ns`**

      Time of file creation expressed in nanoseconds as an integer.
      This attribute is not always available, and may raise
      `AttributeError`.

      New in version 3.12

   **Note:**

      The exact meaning and resolution of the `st_atime`,
      `st_mtime`, `st_ctime` and `st_birthtime` attributes
      depend on the operating system and the file system. For example, on
      Windows systems using the FAT32 file systems, `st_mtime` has
      2-second resolution, and `st_atime` has only 1-day resolution.
      See your operating system documentation for details.

      Similarly, although `st_atime_ns`, `st_mtime_ns`,
      `st_ctime_ns` and `st_birthtime_ns` are always expressed in
      nanoseconds, many systems do not provide nanosecond precision.  On
      systems that do provide nanosecond precision, the floating-point object
      used to store `st_atime`, `st_mtime`, `st_ctime` and
      `st_birthtime` cannot preserve all of it, and as such will be
      slightly inexact. If you need the exact timestamps you should always use
      `st_atime_ns`, `st_mtime_ns`, `st_ctime_ns` and
      `st_birthtime_ns`.

   On some Unix systems (such as Linux), the following attributes may also be
   available:

   **`st_blocks`**

      Number of 512-byte blocks allocated for file.
      This may be smaller than `st_size`/512 when the file has holes.

   **`st_blksize`**

      "Preferred" blocksize for efficient file system I/O. Writing to a file in
      smaller chunks may cause an inefficient read-modify-rewrite.

   **`st_rdev`**

      Type of device if an inode device.

   **`st_flags`**

      User defined flags for file.

   On other Unix systems (such as FreeBSD), the following attributes may be
   available (but may be only filled out if root tries to use them):

   **`st_gen`**

      File generation number.

   On Solaris and derivatives, the following attributes may also be
   available:

   **`st_fstype`**

      String that uniquely identifies the type of the filesystem that
      contains the file.

   On Windows systems, the following attributes are also available:

   **`st_file_attributes`**

      Windows file attributes: `dwFileAttributes` member of the
      `BY_HANDLE_FILE_INFORMATION` structure returned by
      `GetFileInformationByHandle`.
      See the `FILE_ATTRIBUTE_*`
      constants in the `stat` module.

      New in version 3.5

   **`st_reparse_tag`**

      When `st_file_attributes` has the `stat.FILE_ATTRIBUTE_REPARSE_POINT`
      set, this field contains the tag identifying the type of reparse point.
      See the `IO_REPARSE_TAG_*`
      constants in the `stat` module.

   The standard module `stat` defines functions and constants that are
   useful for extracting information from a `stat` structure. (On
   Windows, some items are filled with dummy values.)

   For backward compatibility, a `stat_result` instance is also
   accessible as a tuple of at least 10 integers giving the most important (and
   portable) members of the `stat` structure, in the order
   `st_mode`, `st_ino`, `st_dev`, `st_nlink`,
   `st_uid`, `st_gid`, `st_size`, `st_atime`,
   `st_mtime`, `st_ctime`. More items may be added at the end by
   some implementations. For compatibility with older Python versions,
   accessing `stat_result` as a tuple always returns integers.

   Changed in version 3.5
      Windows now returns the file index as `st_ino` when
      available.

   Changed in version 3.7
      Added the `st_fstype` member to Solaris/derivatives.

   Changed in version 3.8
      Added the `st_reparse_tag` member on Windows.

   Changed in version 3.8
      On Windows, the `st_mode` member now identifies special
      files as `stat.S_IFCHR`, `stat.S_IFIFO` or
      `stat.S_IFBLK` as appropriate.

   Changed in version 3.12
      On Windows, `st_ctime` is deprecated. Eventually, it will
      contain the last metadata change time, for consistency with other
      platforms, but for now still contains creation time.
      Use `st_birthtime` for the creation time.

      On Windows, `st_ino` may now be up to 128 bits, depending
      on the file system. Previously it would not be above 64 bits, and
      larger file identifiers would be arbitrarily packed.

      On Windows, `st_rdev` no longer returns a value. Previously
      it would contain the same as `st_dev`, which was incorrect.

      Added the `st_birthtime` member on Windows.

**`statx(path, mask, *, flags=0, dir_fd=None, follow_symlinks=True)`**

   Get the status of a file or file descriptor by performing a `statx`
   system call on the given path.

   *path* is a `path-like object` or an open file descriptor. *mask* is a
   combination of the module-level `STATX_*` constants
   specifying the information to retrieve. *flags* is a combination of the
   module-level `AT_STATX_*` constants and/or
   `AT_NO_AUTOMOUNT`. Returns a `statx_result` object whose
   `os.statx_result.stx_mask` attribute specifies the information
   actually retrieved (which may differ from *mask*).

   This function supports `specifying a file descriptor`,
   `paths relative to directory descriptors`, and
   `not following symlinks`.

   **See also:** The `statx(2)` man page.

   New in version 3.15

   Changed in version 3.16
      The function can use the syscall directly when libc lacks `statx()`.

**`statx_result`**

   Information about a file returned by `os.statx`.

   `statx_result` has the following attributes:

   **`stx_atime`**

      Time of most recent access expressed in seconds.

      Equal to `None` if `STATX_ATIME` is missing from
      `statx_result.stx_mask`.

   **`stx_atime_ns`**

      Time of most recent access expressed in nanoseconds as an integer.

      Equal to `None` if `STATX_ATIME` is missing from
      `statx_result.stx_mask`.

   **`stx_atomic_write_segments_max`**

      Maximum iovecs for direct I/O with torn-write protection.

      Equal to `None` if `STATX_WRITE_ATOMIC` is missing from
      `statx_result.stx_mask`.

   **`stx_atomic_write_unit_max`**

      Maximum size for direct I/O with torn-write protection.

      Equal to `None` if `STATX_WRITE_ATOMIC` is missing from
      `statx_result.stx_mask`.

   **`stx_atomic_write_unit_max_opt`**

      Maximum optimized size for direct I/O with torn-write protection.

      Equal to `None` if `STATX_WRITE_ATOMIC` is missing from
      `statx_result.stx_mask`.

   **`stx_atomic_write_unit_min`**

      Minimum size for direct I/O with torn-write protection.

      Equal to `None` if `STATX_WRITE_ATOMIC` is missing from
      `statx_result.stx_mask`.

   **`stx_attributes`**

      Bitmask of `STATX_ATTR_*` constants
      specifying the attributes of this file.

   **`stx_attributes_mask`**

      A mask indicating which bits in `stx_attributes` are supported by
      the VFS and the filesystem.

   **`stx_blksize`**

      "Preferred" blocksize for efficient file system I/O. Writing to a file in
      smaller chunks may cause an inefficient read-modify-rewrite.

   **`stx_blocks`**

      Number of 512-byte blocks allocated for file.
      This may be smaller than `stx_size`/512 when the file has holes.

      Equal to `None` if `STATX_BLOCKS` is missing from
      `statx_result.stx_mask`.

   **`stx_btime`**

      Time of file creation expressed in seconds.

      Equal to `None` if `STATX_BTIME` is missing from
      `statx_result.stx_mask`.

   **`stx_btime_ns`**

      Time of file creation expressed in nanoseconds as an integer.

      Equal to `None` if `STATX_BTIME` is missing from
      `statx_result.stx_mask`.

   **`stx_ctime`**

      Time of most recent metadata change expressed in seconds.

      Equal to `None` if `STATX_CTIME` is missing from
      `statx_result.stx_mask`.

   **`stx_ctime_ns`**

      Time of most recent metadata change expressed in nanoseconds as an
      integer.

      Equal to `None` if `STATX_CTIME` is missing from
      `statx_result.stx_mask`.

   **`stx_dev`**

      Identifier of the device on which this file resides.

   **`stx_dev_major`**

      Major number of the device on which this file resides.

   **`stx_dev_minor`**

      Minor number of the device on which this file resides.

   **`stx_dio_mem_align`**

      Direct I/O memory buffer alignment requirement.

      Equal to `None` if `STATX_DIOALIGN` is missing from
      `statx_result.stx_mask`.

   **`stx_dio_offset_align`**

      Direct I/O file offset alignment requirement.

      Equal to `None` if `STATX_DIOALIGN` is missing from
      `statx_result.stx_mask`.

   **`stx_dio_read_offset_align`**

      Direct I/O file offset alignment requirement for reads.

      Equal to `None` if `STATX_DIO_READ_ALIGN` is missing from
      `statx_result.stx_mask`.

   **`stx_gid`**

      Group identifier of the file owner.

      Equal to `None` if `STATX_GID` is missing from
      `statx_result.stx_mask`.

   **`stx_ino`**

      Inode number.

      Equal to `None` if `STATX_INO` is missing from
      `statx_result.stx_mask`.

   **`stx_mask`**

      Bitmask of `STATX_*` constants specifying the
      information retrieved, which may differ from what was requested.

   **`stx_mnt_id`**

      Mount identifier.

      Equal to `None` if `STATX_MNT_ID` is missing from
      `statx_result.stx_mask`.

   **`stx_mode`**

      File mode: file type and file mode bits (permissions).

      Equal to `None` if `STATX_TYPE | STATX_MODE`
      is missing from `statx_result.stx_mask`.

   **`stx_mtime`**

      Time of most recent content modification expressed in seconds.

      Equal to `None` if `STATX_MTIME` is missing from
      `statx_result.stx_mask`.

   **`stx_mtime_ns`**

      Time of most recent content modification expressed in nanoseconds as an
      integer.

      Equal to `None` if `STATX_MTIME` is missing from
      `statx_result.stx_mask`.

   **`stx_nlink`**

      Number of hard links.

      Equal to `None` if `STATX_NLINK` is missing from
      `statx_result.stx_mask`.

   **`stx_rdev`**

      Type of device if an inode device.

   **`stx_rdev_major`**

      Major number of the device this file represents.

   **`stx_rdev_minor`**

      Minor number of the device this file represents.

   **`stx_size`**

      Size of the file in bytes, if it is a regular file or a symbolic link.
      The size of a symbolic link is the length of the pathname it contains,
      without a terminating null byte.

      Equal to `None` if `STATX_SIZE` is missing from
      `statx_result.stx_mask`.

   **`stx_subvol`**

      Subvolume identifier.

      Equal to `None` if `STATX_SUBVOL` is missing from
      `statx_result.stx_mask`.

   **`stx_uid`**

      User identifier of the file owner.

      Equal to `None` if `STATX_UID` is missing from
      `statx_result.stx_mask`.

   **See also:** The `statx(2)` man page.

   New in version 3.15

**`STATX_TYPE`**

          STATX_MODE
          STATX_NLINK
          STATX_UID
          STATX_GID
          STATX_ATIME
          STATX_MTIME
          STATX_CTIME
          STATX_INO
          STATX_SIZE
          STATX_BLOCKS
          STATX_BASIC_STATS
          STATX_BTIME
          STATX_MNT_ID
          STATX_DIOALIGN
          STATX_MNT_ID_UNIQUE
          STATX_SUBVOL
          STATX_WRITE_ATOMIC
          STATX_DIO_READ_ALIGN

   Bitflags for use in the *mask* parameter to `os.statx`.  Some of these
   flags may be available even when their corresponding members in
   `statx_result` are not available.

   New in version 3.15

**`AT_STATX_FORCE_SYNC`**

   A flag for the `os.statx` function.  Requests that the kernel return
   up-to-date information even when doing so is expensive (for example,
   requiring a round trip to the server for a file on a network filesystem).

   New in version 3.15

**`AT_STATX_DONT_SYNC`**

   A flag for the `os.statx` function.  Requests that the kernel return
   cached information if possible.

   New in version 3.15

**`AT_STATX_SYNC_AS_STAT`**

   A flag for the `os.statx` function.  This flag is defined as `0`, so
   it has no effect, but it can be used to explicitly indicate neither
   `AT_STATX_FORCE_SYNC` nor `AT_STATX_DONT_SYNC` is being passed.
   In the absence of the other two flags, the kernel will generally return
   information as fresh as `os.stat` would return.

   New in version 3.15

**`AT_NO_AUTOMOUNT`**

   If the final component of a path is an automount point, operate on the
   automount point instead of performing the automount.  On Linux,
   `os.stat`, `os.fstat` and `os.lstat` always behave this
   way.

   New in version 3.15

**`statvfs(path)`**

   Perform a `statvfs(3)` system call on the given path.  The return value
   is a `statvfs_result` whose attributes describe the filesystem
   on the given path and correspond to the members of the `statvfs`
   structure.

   This function can support `specifying a file descriptor`.

   Changed in version 3.3
      Added support for specifying *path* as an open file descriptor.

   Changed in version 3.6
      Accepts a `path-like object`.

**`statvfs_result`**

   Filesystem statistics returned by `os.statvfs` and `os.fstatvfs`.
   See `statvfs(3)` for more details.

   **`f_bsize`**

      Block size.

   **`f_frsize`**

      Fragment size.

   **`f_blocks`**

      Number of `statvfs_result.f_frsize` sized blocks the filesystem
      can contain.

   **`f_bfree`**

      Number of free blocks.

   **`f_bavail`**

      Number of free blocks for unprivileged users.

   **`f_files`**

      Number of file entries, inodes, the filesystem can contain.

   **`f_ffree`**

      Number of free files entries.

   **`f_favail`**

      Number of free file entries for unprivileged users.

   **`f_flag`**

      Bit-mask of mount flags.  The following flags are defined:
      `ST_RDONLY`, `ST_NOSUID`, `ST_NODEV`,
      `ST_NOEXEC`, `ST_SYNCHRONOUS`, `ST_MANDLOCK`,
      `ST_WRITE`, `ST_APPEND`, `ST_IMMUTABLE`,
      `ST_NOATIME`, `ST_NODIRATIME`, and `ST_RELATIME`.

   **`f_namemax`**

      Filesystem max filename length. OS specific limitations such as
      `Windows MAX_PATH` and those described in Linux
      `pathname(7)` may exist.

   **`f_fsid`**

      Filesystem ID.

      New in version 3.7

The following flags are used in `statvfs_result.f_flag`.

**`ST_RDONLY`**

   Read-only filesystem.

   New in version 3.2

**`ST_NOSUID`**

   Setuid/setgid bits are disabled or not supported.

   New in version 3.2

**`ST_NODEV`**

   Disallow access to device special files.

   New in version 3.4

**`ST_NOEXEC`**

   Disallow program execution.

   New in version 3.4

**`ST_SYNCHRONOUS`**

   Writes are synced at once.

   New in version 3.4

**`ST_MANDLOCK`**

   Allow mandatory locks on an FS.

   New in version 3.4

**`ST_WRITE`**

   Write on file/directory/symlink.

   New in version 3.4

**`ST_APPEND`**

   Append-only file.

   New in version 3.4

**`ST_IMMUTABLE`**

   Immutable file.

   New in version 3.4

**`ST_NOATIME`**

   Do not update access times.

   New in version 3.4

**`ST_NODIRATIME`**

   Do not update directory access times.

   New in version 3.4

**`ST_RELATIME`**

   Update atime relative to mtime/ctime.

   New in version 3.4

**`supports_dir_fd`**

   A `set` object indicating which functions in the `os`
   module accept an open file descriptor for their *dir_fd* parameter.
   Different platforms provide different features, and the underlying
   functionality Python uses to implement the *dir_fd* parameter is not
   available on all platforms Python supports.  For consistency's sake,
   functions that may support *dir_fd* always allow specifying the
   parameter, but will throw an exception if the functionality is used
   when it's not locally available. (Specifying `None` for *dir_fd*
   is always supported on all platforms.)

   To check whether a particular function accepts an open file descriptor
   for its *dir_fd* parameter, use the `in` operator on `supports_dir_fd`.
   As an example, this expression evaluates to `True` if `os.stat`
   accepts open file descriptors for *dir_fd* on the local platform:

```python
os.stat in os.supports_dir_fd
```

   Currently *dir_fd* parameters only work on Unix platforms;
   none of them work on Windows.

   New in version 3.3

**`supports_effective_ids`**

   A `set` object indicating whether `os.access` permits
   specifying `True` for its *effective_ids* parameter on the local platform.
   (Specifying `False` for *effective_ids* is always supported on all
   platforms.)  If the local platform supports it, the collection will contain
   `os.access`; otherwise it will be empty.

   This expression evaluates to `True` if `os.access` supports
   `effective_ids=True` on the local platform:

```python
os.access in os.supports_effective_ids
```

   Currently *effective_ids* is only supported on Unix platforms;
   it does not work on Windows.

   New in version 3.3

**`supports_fd`**

   A `set` object indicating which functions in the
   `os` module permit specifying their *path* parameter as an open file
   descriptor on the local platform.  Different platforms provide different
   features, and the underlying functionality Python uses to accept open file
   descriptors as *path* arguments is not available on all platforms Python
   supports.

   To determine whether a particular function permits specifying an open file
   descriptor for its *path* parameter, use the `in` operator on
   `supports_fd`. As an example, this expression evaluates to `True` if
   `os.chdir` accepts open file descriptors for *path* on your local
   platform:

```python
os.chdir in os.supports_fd
```

   New in version 3.3

**`supports_follow_symlinks`**

   A `set` object indicating which functions in the `os` module
   accept `False` for their *follow_symlinks* parameter on the local platform.
   Different platforms provide different features, and the underlying
   functionality Python uses to implement *follow_symlinks* is not available
   on all platforms Python supports.  For consistency's sake, functions that
   may support *follow_symlinks* always allow specifying the parameter, but
   will throw an exception if the functionality is used when it's not locally
   available.  (Specifying `True` for *follow_symlinks* is always supported
   on all platforms.)

   To check whether a particular function accepts `False` for its
   *follow_symlinks* parameter, use the `in` operator on
   `supports_follow_symlinks`.  As an example, this expression evaluates
   to `True` if you may specify `follow_symlinks=False` when calling
   `os.stat` on the local platform:

```python
os.stat in os.supports_follow_symlinks
```

   New in version 3.3

**`symlink(src, dst, target_is_directory=False, *, dir_fd=None)`**

   Create a symbolic link pointing to *src* named *dst*.

   The *src* parameter refers to the target of the link (the file or directory being linked to),
   and *dst* is the name of the link being created.

   On Windows, a symlink represents either a file or a directory, and does not
   morph to the target dynamically.  If the target is present, the type of the
   symlink will be created to match. Otherwise, the symlink will be created
   as a directory if *target_is_directory* is `True` or a file symlink (the
   default) otherwise.  On non-Windows platforms, *target_is_directory* is ignored.

   This function can support `paths relative to directory descriptors`.

   **Note:**

      On newer versions of Windows 10, unprivileged accounts can create symlinks
      if Developer Mode is enabled. When Developer Mode is not available/enabled,
      the *SeCreateSymbolicLinkPrivilege* privilege is required, or the process
      must be run as an administrator.

      `OSError` is raised when the function is called by an unprivileged
      user.

   Changed in version 3.2
      Added support for Windows 6.0 (Vista) symbolic links.

   Changed in version 3.3
      Added the *dir_fd* parameter, and now allow *target_is_directory*
      on non-Windows platforms.

   Changed in version 3.6
      Accepts a `path-like object` for *src* and *dst*.

   Changed in version 3.8
      Added support for unelevated symlinks on Windows with Developer Mode.

**`sync()`**

   Force write of everything to disk.

   New in version 3.3

**`truncate(path, length)`**

   Truncate the file corresponding to *path*, so that it is at most
   *length* bytes in size.

   This function can support `specifying a file descriptor`.

   New in version 3.3

   Changed in version 3.5
      Added support for Windows

   Changed in version 3.6
      Accepts a `path-like object`.

**`unlink(path, *, dir_fd=None)`**

   Remove (delete) the file *path*.  This function is semantically
   identical to `remove`; the `unlink` name is its
   traditional Unix name.  Please see the documentation for
   `remove` for further information.

   Changed in version 3.3
      Added the *dir_fd* parameter.

   Changed in version 3.6
      Accepts a `path-like object`.

**`utime(path, times=None, *[, ns], dir_fd=None, follow_symlinks=True)`**

   Set the access and modified times of the file specified by *path*.

   `utime` takes two optional parameters, *times* and *ns*.
   These specify the times set on *path* and are used as follows:

   - If *ns* is specified,
     it must be a 2-tuple of the form `(atime_ns, mtime_ns)`
     where each member is an int expressing nanoseconds.
   - If *times* is not `None`,
     it must be a 2-tuple of the form `(atime, mtime)`
     where each member is a real number expressing seconds,
     rounded down to nanoseconds.
   - If *times* is `None` and *ns* is unspecified,
     this is equivalent to specifying `ns=(atime_ns, mtime_ns)`
     where both times are the current time.

   It is an error to specify tuples for both *times* and *ns*.

   Note that the exact times you set here may not be returned by a subsequent
   `os.stat` call, depending on the resolution with which your operating
   system records access and modification times; see `os.stat`. The best
   way to preserve exact times is to use the *st_atime_ns* and *st_mtime_ns*
   fields from the `os.stat` result object with the *ns* parameter to
   `utime`.

   This function can support `specifying a file descriptor`,
   `paths relative to directory descriptors` and `not
   following symlinks`.

   Changed in version 3.3
      Added support for specifying *path* as an open file descriptor,
      and the *dir_fd*, *follow_symlinks*, and *ns* parameters.

   Changed in version 3.6
      Accepts a `path-like object`.

   Changed in version 3.15
      Accepts any real numbers as *times*, not only integers or floats.

**`walk(top, topdown=True, onerror=None, followlinks=False)`**

   Generate the file names in a directory tree by walking the tree
   either top-down or bottom-up. For each directory in the tree rooted at directory
   *top* (including *top* itself), it yields a 3-tuple ``(dirpath, dirnames,
   filenames)``.

   *dirpath* is a string, the path to the directory.  *dirnames* is a list of the
   names of the subdirectories in *dirpath* (including symlinks to directories,
   and excluding `'.'` and `'..'`).
   *filenames* is a list of the names of the non-directory files in *dirpath*.
   Note that the names in the lists contain no path components.  To get a full path
   (which begins with *top*) to a file or directory in *dirpath*, do
   `os.path.join(dirpath, name)`.  Whether or not the lists are sorted
   depends on the file system.  If a file is removed from or added to the
   *dirpath* directory during generating the lists, whether a name for that
   file be included is unspecified.

   If optional argument *topdown* is `True` or not specified, the triple for a
   directory is generated before the triples for any of its subdirectories
   (directories are generated top-down).  If *topdown* is `False`, the triple
   for a directory is generated after the triples for all of its subdirectories
   (directories are generated bottom-up). No matter the value of *topdown*, the
   list of subdirectories is retrieved before the tuples for the directory and
   its subdirectories are generated.

   When *topdown* is `True`, the caller can modify the *dirnames* list in-place
   (perhaps using `del` or slice assignment), and `walk` will only
   recurse into the subdirectories whose names remain in *dirnames*; this can be
   used to prune the search, impose a specific order of visiting, or even to inform
   `walk` about directories the caller creates or renames before it resumes
   `walk` again.  Modifying *dirnames* when *topdown* is `False` has
   no effect on the behavior of the walk, because in bottom-up mode the directories
   in *dirnames* are generated before *dirpath* itself is generated.

   By default, errors from the `scandir` call are ignored.  If optional
   argument *onerror* is specified, it should be a function; it will be called with
   one argument, an `OSError` instance.  It can report the error to continue
   with the walk, or raise the exception to abort the walk.  Note that the filename
   is available as the `filename` attribute of the exception object.

   By default, `walk` will not walk down into symbolic links that resolve to
   directories. Set *followlinks* to `True` to visit directories pointed to by
   symlinks, on systems that support them.

   **Note:**

      Be aware that setting *followlinks* to `True` can lead to infinite
      recursion if a link points to a parent directory of itself. `walk`
      does not keep track of the directories it visited already.

   **Note:**

      If you pass a relative pathname, don't change the current working directory
      between resumptions of `walk`.  `walk` never changes the current
      directory, and assumes that its caller doesn't either.

   This example displays the number of bytes taken by non-directory files in each
   directory under the starting directory, except that it doesn't look under any
   `__pycache__` subdirectory:

```python
import os
from os.path import join, getsize
for root, dirs, files in os.walk('python/Lib/xml'):
    print(root, "consumes", end=" ")
    print(sum(getsize(join(root, name)) for name in files), end=" ")
    print("bytes in", len(files), "non-directory files")
    if '__pycache__' in dirs:
        dirs.remove('__pycache__')  # don't visit __pycache__ directories
```

   In the next example (simple implementation of `shutil.rmtree`),
   walking the tree bottom-up is essential, `rmdir` doesn't allow
   deleting a directory before the directory is empty:

```python
# Delete everything reachable from the directory named in "top",
# assuming there are no symbolic links.
# CAUTION:  This is dangerous!  For example, if top == '/', it
# could delete all your disk files.
import os
for root, dirs, files in os.walk(top, topdown=False):
    for name in files:
        os.remove(os.path.join(root, name))
    for name in dirs:
        os.rmdir(os.path.join(root, name))
os.rmdir(top)
```

   Changed in version 3.5
      This function now calls `os.scandir` instead of `os.listdir`,
      making it faster by reducing the number of calls to `os.stat`.

   Changed in version 3.6
      Accepts a `path-like object`.

**`fwalk(top='.', topdown=True, onerror=None, *, follow_symlinks=False, dir_fd=None)`**

   This behaves exactly like `walk`, except that it yields a 4-tuple
   `(dirpath, dirnames, filenames, dirfd)`, and it supports `dir_fd`.

   *dirpath*, *dirnames* and *filenames* are identical to `walk` output,
   and *dirfd* is a file descriptor referring to the directory *dirpath*.

   This function always supports `paths relative to directory descriptors` and `not following symlinks`.  Note however
   that, unlike other functions, the `fwalk` default value for
   *follow_symlinks* is `False`.

   **Note:**

      Since `fwalk` yields file descriptors, those are only valid until
      the next iteration step, so you should duplicate them (e.g. with
      `dup`) if you want to keep them longer.

   This example displays the number of bytes taken by non-directory files in each
   directory under the starting directory, except that it doesn't look under any
   `__pycache__` subdirectory:

```python
import os
for root, dirs, files, rootfd in os.fwalk('python/Lib/xml'):
    print(root, "consumes", end=" ")
    print(sum([os.stat(name, dir_fd=rootfd).st_size for name in files]),
          end=" ")
    print("bytes in", len(files), "non-directory files")
    if '__pycache__' in dirs:
        dirs.remove('__pycache__')  # don't visit __pycache__ directories
```

   In the next example, walking the tree bottom-up is essential:
   `rmdir` doesn't allow deleting a directory before the directory is
   empty:

```python
# Delete everything reachable from the directory named in "top",
# assuming there are no symbolic links.
# CAUTION:  This is dangerous!  For example, if top == '/', it
# could delete all your disk files.
import os
for root, dirs, files, rootfd in os.fwalk(top, topdown=False):
    for name in files:
        os.unlink(name, dir_fd=rootfd)
    for name in dirs:
        os.rmdir(name, dir_fd=rootfd)
```

   New in version 3.3

   Changed in version 3.6
      Accepts a `path-like object`.

   Changed in version 3.7
      Added support for `bytes` paths.

**`memfd_create(name[, flags=os.MFD_CLOEXEC])`**

   Create an anonymous file and return a file descriptor that refers to it.
   *flags* must be one of the `os.MFD_*` constants available on the system
   (or a bitwise ORed combination of them).  By default, the new file
   descriptor is `non-inheritable`.

   The name supplied in *name* is used as a filename and will be displayed as
   the target of the corresponding symbolic link in the directory
   `/proc/self/fd/`. The displayed name is always prefixed with `memfd:`
   and serves only for debugging purposes. Names do not affect the behavior of
   the file descriptor, and as such multiple files can have the same name
   without any side effects.

   New in version 3.8

   Changed in version 3.16
      The function is now also available when Python is built against a libc
      that lacks `memfd_create()`, such as glibc older than 2.27.

**`MFD_CLOEXEC`**

          MFD_ALLOW_SEALING
          MFD_HUGETLB
          MFD_HUGE_SHIFT
          MFD_HUGE_MASK
          MFD_HUGE_64KB
          MFD_HUGE_512KB
          MFD_HUGE_1MB
          MFD_HUGE_2MB
          MFD_HUGE_8MB
          MFD_HUGE_16MB
          MFD_HUGE_32MB
          MFD_HUGE_256MB
          MFD_HUGE_512MB
          MFD_HUGE_1GB
          MFD_HUGE_2GB
          MFD_HUGE_16GB

   These flags can be passed to `memfd_create`.

   New in version 3.8

**`eventfd(initval[, flags=os.EFD_CLOEXEC])`**

   Create and return an event file descriptor. The file descriptors supports
   raw `read` and `write` with a buffer size of 8,
   `select.select`, `select.poll` and similar. See man page
   `eventfd(2)` for more information.  By default, the
   new file descriptor is `non-inheritable`.

   *initval* is the initial value of the event counter. The initial value
   must be a 32 bit unsigned integer. Please note that the initial value is
   limited to a 32 bit unsigned int although the event counter is an unsigned
   64 bit integer with a maximum value of 2\ `64`\ -\ 2.

   *flags* can be constructed from `EFD_CLOEXEC`,
   `EFD_NONBLOCK`, and `EFD_SEMAPHORE`.

   If `EFD_SEMAPHORE` is specified and the event counter is non-zero,
   `eventfd_read` returns 1 and decrements the counter by one.

   If `EFD_SEMAPHORE` is not specified and the event counter is
   non-zero, `eventfd_read` returns the current event counter value and
   resets the counter to zero.

   If the event counter is zero and `EFD_NONBLOCK` is not
   specified, `eventfd_read` blocks.

   `eventfd_write` increments the event counter. Write blocks if the
   write operation would increment the counter to a value larger than
   2\ `64`\ -\ 2.

   Example:

```python
import os

# semaphore with start value '1'
fd = os.eventfd(1, os.EFD_SEMAPHORE | os.EFD_CLOEXEC)
try:
    # acquire semaphore
    v = os.eventfd_read(fd)
    try:
        do_work()
    finally:
        # release semaphore
        os.eventfd_write(fd, v)
finally:
    os.close(fd)
```

   New in version 3.10

**`eventfd_read(fd)`**

   Read value from an `eventfd` file descriptor and return a 64 bit
   unsigned int. The function does not verify that *fd* is an `eventfd`.

   New in version 3.10

**`eventfd_write(fd, value)`**

   Add value to an `eventfd` file descriptor. *value* must be a 64 bit
   unsigned int. The function does not verify that *fd* is an `eventfd`.

   New in version 3.10

**`EFD_CLOEXEC`**

   Set close-on-exec flag for new `eventfd` file descriptor.

   New in version 3.10

**`EFD_NONBLOCK`**

   Set `O_NONBLOCK` status flag for new `eventfd` file
   descriptor.

   New in version 3.10

**`EFD_SEMAPHORE`**

   Provide semaphore-like semantics for reads from an `eventfd` file
   descriptor. On read the internal counter is decremented by one.

   New in version 3.10

### Timer File Descriptors

New in version 3.13

These functions provide support for Linux's *timer file descriptor* API.
Naturally, they are all only available on Linux.

**`timerfd_create(clockid, /, *, flags=0)`**

   Create and return a timer file descriptor (*timerfd*).

   The file descriptor returned by `timerfd_create` supports:

   - `read`
   - `select.select`
   - `select.poll`

   The file descriptor's `read` method can be called with a buffer size
   of 8. If the timer has already expired one or more times, `read`
   returns the number of expirations with the host's endianness, which may be
   converted to an `int` by `int.from_bytes(x, byteorder=sys.byteorder)`.

   `select.select` and `select.poll` can be used to wait until
   timer expires and the file descriptor is readable.

   *clockid* must be a valid `clock ID`,
   as defined in the `time` module:

   - `time.CLOCK_REALTIME`
   - `time.CLOCK_MONOTONIC`
   - `time.CLOCK_BOOTTIME` (Since Linux 3.15 for timerfd_create)

   If *clockid* is `time.CLOCK_REALTIME`, a settable system-wide
   real-time clock is used. If the system clock is changed, the timer setting
   needs to be updated. To cancel the timer when the system clock is changed, see
   `TFD_TIMER_CANCEL_ON_SET`.

   If *clockid* is `time.CLOCK_MONOTONIC`, a non-settable monotonically
   increasing clock is used. Even if the system clock is changed, the timer
   setting will not be affected.

   If *clockid* is `time.CLOCK_BOOTTIME`, it is the same as
   `time.CLOCK_MONOTONIC` except it includes any time that the system
   is suspended.

   The file descriptor's behaviour can be modified by specifying a *flags* value.
   Any of the following variables may be used, combined using bitwise OR
   (the `|` operator):

   - `TFD_NONBLOCK`
   - `TFD_CLOEXEC`

   If `TFD_NONBLOCK` is not set as a flag, `read` blocks until
   the timer expires. If it is set as a flag, `read` doesn't block, but
   if there hasn't been an expiration since the last call to read,
   `read` raises `OSError` with `errno` set to
   `errno.EAGAIN`.

   `TFD_CLOEXEC` is always set by Python automatically.

   The file descriptor must be closed with `os.close` when it is no
   longer needed, or else the file descriptor will be leaked.

   **See also:** The `timerfd_create(2)` man page.

   New in version 3.13

**`timerfd_settime(fd, /, *, flags=0, initial=0.0, interval=0.0)`**

   Alter a timer file descriptor's internal timer.
   This function operates the same interval timer as `timerfd_settime_ns`.

   *fd* must be a valid timer file descriptor.

   The timer's behaviour can be modified by specifying a *flags* value.
   Any of the following variables may be used, combined using bitwise OR
   (the `|` operator):

   - `TFD_TIMER_ABSTIME`
   - `TFD_TIMER_CANCEL_ON_SET`

   The timer is disabled by setting *initial* to zero (`0`).
   If *initial* is greater than zero, the timer is enabled.
   If *initial* is less than zero, it raises an `OSError` exception
   with `errno` set to `errno.EINVAL`.

   By default the timer will fire when *initial* seconds have elapsed.

   However, if the `TFD_TIMER_ABSTIME` flag is set,
   the timer will fire when the timer's clock
   (set by *clockid* in `timerfd_create`) reaches *initial* seconds.

   The timer's interval is set by the *interval* real number.
   If *interval* is zero, the timer only fires once, on the initial expiration.
   If *interval* is greater than zero, the timer fires every time *interval*
   seconds have elapsed since the previous expiration.
   If *interval* is less than zero, it raises `OSError` with `errno`
   set to `errno.EINVAL`.

   If the `TFD_TIMER_CANCEL_ON_SET` flag is set along with
   `TFD_TIMER_ABSTIME` and the clock for this timer is
   `time.CLOCK_REALTIME`, the timer is marked as cancelable if the
   real-time clock is changed discontinuously. Reading the descriptor is
   aborted with the error `errno.ECANCELED`.

   Linux manages system clock as UTC. A daylight-savings time transition is
   done by changing time offset only and doesn't cause discontinuous system
   clock change.

   Discontinuous system clock change will be caused by the following events:

   - `settimeofday`
   - `clock_settime`
   - set the system date and time by `date` command

   Return a two-item tuple of (`next_expiration`, `interval`) from
   the previous timer state, before this function executed.

   **See also:**

      `timerfd_create(2)`, `timerfd_settime(2)`,
      `settimeofday(2)`, `clock_settime(2)`,
      and `date(1)`.

   New in version 3.13

**`timerfd_settime_ns(fd, /, *, flags=0, initial=0, interval=0)`**

   Similar to `timerfd_settime`, but use time as nanoseconds.
   This function operates the same interval timer as `timerfd_settime`.

   New in version 3.13

**`timerfd_gettime(fd, /)`**

   Return a two-item tuple of floats (`next_expiration`, `interval`).

   `next_expiration` denotes the relative time until the timer next fires,
   regardless of if the `TFD_TIMER_ABSTIME` flag is set.

   `interval` denotes the timer's interval.
   If zero, the timer will only fire once, after `next_expiration` seconds
   have elapsed.

   **See also:** `timerfd_gettime(2)`

   New in version 3.13

**`timerfd_gettime_ns(fd, /)`**

   Similar to `timerfd_gettime`, but return time as nanoseconds.

   New in version 3.13

**`TFD_NONBLOCK`**

   A flag for the `timerfd_create` function,
   which sets the `O_NONBLOCK` status flag for the new timer file
   descriptor. If `TFD_NONBLOCK` is not set as a flag, `read` blocks.

   New in version 3.13

**`TFD_CLOEXEC`**

   A flag for the `timerfd_create` function,
   If `TFD_CLOEXEC` is set as a flag, set close-on-exec flag for new file
   descriptor.

   New in version 3.13

**`TFD_TIMER_ABSTIME`**

   A flag for the `timerfd_settime` and `timerfd_settime_ns` functions.
   If this flag is set, *initial* is interpreted as an absolute value on the
   timer's clock (in UTC seconds or nanoseconds since the Unix Epoch).

   New in version 3.13

**`TFD_TIMER_CANCEL_ON_SET`**

   A flag for the `timerfd_settime` and `timerfd_settime_ns`
   functions along with `TFD_TIMER_ABSTIME`.
   The timer is cancelled when the time of the underlying clock changes
   discontinuously.

   New in version 3.13

### Linux extended attributes

New in version 3.3

These functions are all available on Linux only.

**`getxattr(path, attribute, *, follow_symlinks=True)`**

   Return the value of the extended filesystem attribute *attribute* for
   *path*. *attribute* can be bytes or str (directly or indirectly through the
   `PathLike` interface). If it is str, it is encoded with the filesystem
   encoding.

   This function can support `specifying a file descriptor` and
   `not following symlinks`.

   Changed in version 3.6
      Accepts a `path-like object` for *path* and *attribute*.

**`listxattr(path=None, *, follow_symlinks=True)`**

   Return a list of the extended filesystem attributes on *path*.  The
   attributes in the list are represented as strings decoded with the filesystem
   encoding.  If *path* is `None`, `listxattr` will examine the current
   directory.

   This function can support `specifying a file descriptor` and
   `not following symlinks`.

   Changed in version 3.6
      Accepts a `path-like object`.

   Changed in version 3.15
      `os.listxattr(-1)` now fails with `OSError(errno.EBADF)` rather than
      listing extended attributes of the current directory.

**`removexattr(path, attribute, *, follow_symlinks=True)`**

   Removes the extended filesystem attribute *attribute* from *path*.
   *attribute* should be bytes or str (directly or indirectly through the
   `PathLike` interface). If it is a string, it is encoded
   with the `filesystem encoding and error handler`.

   This function can support `specifying a file descriptor` and
   `not following symlinks`.

   Changed in version 3.6
      Accepts a `path-like object` for *path* and *attribute*.

**`setxattr(path, attribute, value, flags=0, *, follow_symlinks=True)`**

   Set the extended filesystem attribute *attribute* on *path* to *value*.
   *attribute* must be a bytes or str with no embedded NULs (directly or
   indirectly through the `PathLike` interface). If it is a str,
   it is encoded with the `filesystem encoding and error handler`.  *flags* may be
   `XATTR_REPLACE` or `XATTR_CREATE`. If `XATTR_REPLACE` is
   given and the attribute does not exist, `ENODATA` will be raised.
   If `XATTR_CREATE` is given and the attribute already exists, the
   attribute will not be created and `EEXISTS` will be raised.

   This function can support `specifying a file descriptor` and
   `not following symlinks`.

   **Note:**

      A bug in Linux kernel versions less than 2.6.39 caused the flags argument
      to be ignored on some filesystems.

   Changed in version 3.6
      Accepts a `path-like object` for *path* and *attribute*.

**`XATTR_SIZE_MAX`**

   The maximum size the value of an extended attribute can be. Currently, this
   is 64 KiB on Linux.

**`XATTR_CREATE`**

   This is a possible value for the flags argument in `setxattr`. It
   indicates the operation must create an attribute.

**`XATTR_REPLACE`**

   This is a possible value for the flags argument in `setxattr`. It
   indicates the operation must replace an existing attribute.

---
Source: Python documentation, https://docs.python.org/3/library/os.html. Licence: PSF License 2, examples 0BSD.
