# pathlib --- Object-oriented filesystem paths: Concrete paths

Concrete paths are subclasses of the pure path classes.  In addition to
operations provided by the latter, they also provide methods to do system
calls on path objects.  There are three ways to instantiate concrete paths:

**`Path(*pathsegments)`**

   A subclass of `PurePath`, this class represents concrete paths of
   the system's path flavour (instantiating it creates either a
   `PosixPath` or a `WindowsPath`):

```python
>>> Path('setup.py')
PosixPath('setup.py')
```

   *pathsegments* is specified similarly to `PurePath`.

**`PosixPath(*pathsegments)`**

   A subclass of `Path` and `PurePosixPath`, this class
   represents concrete non-Windows filesystem paths:

```python
>>> PosixPath('/etc/hosts')
PosixPath('/etc/hosts')
```

   *pathsegments* is specified similarly to `PurePath`.

   Changed in version 3.13
      Raises `UnsupportedOperation` on Windows. In previous versions,
      `NotImplementedError` was raised instead.

**`WindowsPath(*pathsegments)`**

   A subclass of `Path` and `PureWindowsPath`, this class
   represents concrete Windows filesystem paths:

```python
>>> WindowsPath('c:/', 'Users', 'Ximénez')
WindowsPath('c:/Users/Ximénez')
```

   *pathsegments* is specified similarly to `PurePath`.

   Changed in version 3.13
      Raises `UnsupportedOperation` on non-Windows platforms. In previous
      versions, `NotImplementedError` was raised instead.

You can only instantiate the class flavour that corresponds to your system
(allowing system calls on non-compatible path flavours could lead to
bugs or failures in your application):

```python
>>> import os
>>> os.name
'posix'
>>> Path('setup.py')
PosixPath('setup.py')
>>> PosixPath('setup.py')
PosixPath('setup.py')
>>> WindowsPath('setup.py')
Traceback (most recent call last):
  File "<stdin>", line 1, in <module>
  File "pathlib.py", line 798, in __new__
    % (cls.__name__,))
UnsupportedOperation: cannot instantiate 'WindowsPath' on your system
```

Some concrete path methods can raise an `OSError` if a system call fails
(for example because the path doesn't exist).

### Parsing and generating URIs

Concrete path objects can be created from, and represented as, 'file' URIs
conforming to `8089`.

**Note:**

   File URIs are not portable across machines with different
   `filesystem encodings`.

**`Path.from_uri(uri)`**

   Return a new path object from parsing a 'file' URI. For example:

```python
>>> p = Path.from_uri('file:///etc/hosts')
PosixPath('/etc/hosts')
```

   On Windows, DOS device and UNC paths may be parsed from URIs:

```python
>>> p = Path.from_uri('file:///c:/windows')
WindowsPath('c:/windows')
>>> p = Path.from_uri('file://server/share')
WindowsPath('//server/share')
```

   Several variant forms are supported:

```python
>>> p = Path.from_uri('file:////server/share')
WindowsPath('//server/share')
>>> p = Path.from_uri('file://///server/share')
WindowsPath('//server/share')
>>> p = Path.from_uri('file:c:/windows')
WindowsPath('c:/windows')
>>> p = Path.from_uri('file:/c|/windows')
WindowsPath('c:/windows')
```

   `ValueError` is raised if the URI does not start with `file:`, or
   the parsed path isn't absolute.

   New in version 3.13

   Changed in version 3.14
      The URL authority is discarded if it matches the local hostname.
      Otherwise, if the authority isn't empty or `localhost`, then on
      Windows a UNC path is returned (as before), and on other platforms a
      `ValueError` is raised.

**`Path.as_uri()`**

   Represent the path as a 'file' URI.  `ValueError` is raised if
   the path isn't absolute.

```python
>>> p = PosixPath('/etc/passwd')
>>> p.as_uri()
'file:///etc/passwd'
>>> p = WindowsPath('c:/Windows')
>>> p.as_uri()
'file:///c:/Windows'
```

      Calling this method from `PurePath` rather than `Path` is
      possible but deprecated. The method's use of `os.fsencode` makes
      it strictly impure.

### Expanding and resolving paths

**`Path.home()`**

   Return a new path object representing the user's home directory (as
   returned by `os.path.expanduser` with `~` construct). If the home
   directory can't be resolved, `RuntimeError` is raised.

```python
>>> Path.home()
PosixPath('/home/antoine')
```

   New in version 3.5

**`Path.expanduser()`**

   Return a new path with expanded `~` and `~user` constructs,
   as returned by `os.path.expanduser`. If a home directory can't be
   resolved, `RuntimeError` is raised.

```python
>>> p = PosixPath('~/films/Monty Python')
>>> p.expanduser()
PosixPath('/home/eric/films/Monty Python')
```

   New in version 3.5

**`Path.cwd()`**

   Return a new path object representing the current directory (as returned
   by `os.getcwd`):

```python
>>> Path.cwd()
PosixPath('/home/antoine/pathlib')
```

**`Path.absolute()`**

   Make the path absolute, without normalization or resolving symlinks.
   Returns a new path object:

```python
>>> p = Path('tests')
>>> p
PosixPath('tests')
>>> p.absolute()
PosixPath('/home/antoine/pathlib/tests')
```

**`Path.resolve(strict=False)`**

   Make the path absolute, resolving any symlinks.  A new path object is
   returned:

```python
>>> p = Path()
>>> p
PosixPath('.')
>>> p.resolve()
PosixPath('/home/antoine/pathlib')
```

   "`..`" components are also eliminated (this is the only method to do so):

```python
>>> p = Path('docs/../setup.py')
>>> p.resolve()
PosixPath('/home/antoine/pathlib/setup.py')
```

   If a path doesn't exist or a symlink loop is encountered, and *strict* is
   `True`, `OSError` is raised.  If *strict* is `False`, the path is
   resolved as far as possible and any remainder is appended without checking
   whether it exists.

   Changed in version 3.6
      The *strict* parameter was added (pre-3.6 behavior is strict).

   Changed in version 3.13
      Symlink loops are treated like other errors: `OSError` is raised in
      strict mode, and no exception is raised in non-strict mode. In previous
      versions, `RuntimeError` is raised no matter the value of *strict*.

**`Path.readlink()`**

   Return the path to which the symbolic link points (as returned by
   `os.readlink`):

```python
>>> p = Path('mylink')
>>> p.symlink_to('setup.py')
>>> p.readlink()
PosixPath('setup.py')
```

   New in version 3.9

   Changed in version 3.13
      Raises `UnsupportedOperation` if `os.readlink` is not
      available. In previous versions, `NotImplementedError` was raised.

### Querying file type and status

Changed in version 3.8

   `Path.exists`, `Path.is_dir`, `Path.is_file`,
   `Path.is_mount`, `Path.is_symlink`,
   `Path.is_block_device`, `Path.is_char_device`,
   `Path.is_fifo`, `Path.is_socket` now return `False`
   instead of raising an exception for paths that contain characters
   unrepresentable at the OS level.

Changed in version 3.14

   The methods given above now return `False` instead of raising any
   `OSError` exception from the operating system. In previous versions,
   some kinds of `OSError` exception are raised, and others suppressed.
   The new behaviour is consistent with `os.path.exists`,
   `os.path.isdir`, etc. Use `Path.stat` to retrieve the file
   status without suppressing exceptions.

**`Path.stat(*, follow_symlinks=True)`**

   Return an `os.stat_result` object containing information about this path, like `os.stat`.
   The result is looked up at each call to this method.

   This method normally follows symlinks; to stat a symlink add the argument
   `follow_symlinks=False`, or use `Path.lstat`.

```python
>>> p = Path('setup.py')
>>> p.stat().st_size
956
>>> p.stat().st_mtime
1327883547.852554
```

   Changed in version 3.10
      The *follow_symlinks* parameter was added.

**`Path.lstat()`**

   Like `Path.stat` but, if the path points to a symbolic link, return
   the symbolic link's information rather than its target's.

**`Path.exists(*, follow_symlinks=True)`**

   Return `True` if the path points to an existing file or directory and
   `False` if the path is invalid, inaccessible or missing.
   Use `Path.stat` to distinguish between these cases.

   This method normally follows symlinks; to check if a symlink exists, add
   the argument `follow_symlinks=False`.

```python
>>> Path('').exists()  # The current directory.
True
>>> Path('.').exists()
True
>>> Path('setup.py').exists()
True
>>> Path('/etc').exists()
True
>>> Path('nonexistentfile').exists()
False
```

   Changed in version 3.12
      The *follow_symlinks* parameter was added.

**`Path.is_file(*, follow_symlinks=True)`**

   Return `True` if the path points to a regular file. `False` will be
   returned if the path is invalid, inaccessible or missing, or if it points
   to something other than a regular file. Use `Path.stat` to
   distinguish between these cases.

   This method normally follows symlinks; to exclude symlinks, add the
   argument `follow_symlinks=False`.

   Changed in version 3.13
      The *follow_symlinks* parameter was added.

**`Path.is_dir(*, follow_symlinks=True)`**

   Return `True` if the path points to a directory. `False` will be
   returned if the path is invalid, inaccessible or missing, or if it points
   to something other than a directory. Use `Path.stat` to distinguish
   between these cases.

   This method normally follows symlinks; to exclude symlinks to directories,
   add the argument `follow_symlinks=False`.

   Changed in version 3.13
      The *follow_symlinks* parameter was added.

**`Path.is_symlink()`**

   Return `True` if the path points to a symbolic link, even if that symlink
   is broken. `False` will be returned if the path is invalid, inaccessible
   or missing, or if it points to something other than a symbolic link. Use
   `Path.stat` to distinguish between these cases.

**`Path.is_junction()`**

   Return `True` if the path points to a junction, and `False` for any other
   type of file. Currently only Windows supports junctions.

   New in version 3.12

**`Path.is_mount()`**

   Return `True` if the path is a `mount point`: a point in a
   file system where a different file system has been mounted.  On POSIX, the
   function checks whether *path*'s parent, `path/..`, is on a different
   device than *path*, or whether `path/..` and *path* point to the same
   i-node on the same device --- this should detect mount points for all Unix
   and POSIX variants.  On Windows, a mount point is considered to be a drive
   letter root (e.g. `c:\`), a UNC share (e.g. `\\server\share`), or a
   mounted filesystem directory.

   New in version 3.7

   Changed in version 3.12
      Windows support was added.

**`Path.is_socket()`**

   Return `True` if the path points to a Unix socket. `False` will be
   returned if the path is invalid, inaccessible or missing, or if it points
   to something other than a Unix socket. Use `Path.stat` to
   distinguish between these cases.

**`Path.is_fifo()`**

   Return `True` if the path points to a FIFO. `False` will be returned if
   the path is invalid, inaccessible or missing, or if it points to something
   other than a FIFO. Use `Path.stat` to distinguish between these
   cases.

**`Path.is_block_device()`**

   Return `True` if the path points to a block device. `False` will be
   returned if the path is invalid, inaccessible or missing, or if it points
   to something other than a block device. Use `Path.stat` to
   distinguish between these cases.

**`Path.is_char_device()`**

   Return `True` if the path points to a character device. `False` will be
   returned if the path is invalid, inaccessible or missing, or if it points
   to something other than a character device. Use `Path.stat` to
   distinguish between these cases.

**`Path.samefile(other_path)`**

   Return whether this path points to the same file as *other_path*, which
   can be either a Path object, or a string.  The semantics are similar
   to `os.path.samefile` and `os.path.samestat`.

   An `OSError` can be raised if either file cannot be accessed for some
   reason.

```python
>>> p = Path('spam')
>>> q = Path('eggs')
>>> p.samefile(q)
False
>>> p.samefile('spam')
True
```

   New in version 3.5

**`Path.info`**

   A `pathlib.types.PathInfo` object that supports querying file type
   information. The object exposes methods that cache their results, which can
   help reduce the number of system calls needed when switching on file type.
   For example:

```python
>>> p = Path('src')
>>> if p.info.is_symlink():
...     print('symlink')
... elif p.info.is_dir():
...     print('directory')
... elif p.info.exists():
...     print('something else')
... else:
...     print('not found')
...
directory
```

   If the path was generated from `Path.iterdir` then this attribute is
   initialized with some information about the file type gleaned from scanning
   the parent directory. Merely accessing `Path.info` does not perform
   any filesystem queries.

   To fetch up-to-date information, it's best to call `Path.is_dir`,
   `Path.is_file` and `Path.is_symlink` rather than methods of
   this attribute. There is no way to reset the cache; instead you can create
   a new path object with an empty info cache via `p = Path(p)`.

   New in version 3.14

### Reading and writing files

**`Path.open(mode='r', buffering=-1, encoding=None, errors=None, newline=None)`**

   Open the file pointed to by the path, like the built-in `open`
   function does:

```python
>>> p = Path('setup.py')
>>> with p.open() as f:
...     f.readline()
...
'#!/usr/bin/env python3\n'
```

**`Path.read_text(encoding=None, errors=None, newline=None)`**

   Return the decoded contents of the pointed-to file as a string:

```python
>>> p = Path('my_text_file')
>>> p.write_text('Text file contents')
18
>>> p.read_text()
'Text file contents'
```

   The file is opened and then closed. The optional parameters have the same
   meaning as in `open`.

   New in version 3.5

   Changed in version 3.13
      The *newline* parameter was added.

**`Path.read_bytes()`**

   Return the binary contents of the pointed-to file as a bytes object:

```python
>>> p = Path('my_binary_file')
>>> p.write_bytes(b'Binary file contents')
20
>>> p.read_bytes()
b'Binary file contents'
```

   New in version 3.5

**`Path.write_text(data, encoding=None, errors=None, newline=None)`**

   Open the file pointed to in text mode, write *data* to it, and close the
   file:

```python
>>> p = Path('my_text_file')
>>> p.write_text('Text file contents')
18
>>> p.read_text()
'Text file contents'
```

   Return the number of characters written.

   An existing file of the same name is overwritten. The optional parameters
   have the same meaning as in `open`.

   New in version 3.5

   Changed in version 3.10
      The *newline* parameter was added.

**`Path.write_bytes(data)`**

   Open the file pointed to in bytes mode, write *data* to it, and close the
   file:

```python
>>> p = Path('my_binary_file')
>>> p.write_bytes(b'Binary file contents')
20
>>> p.read_bytes()
b'Binary file contents'
```

   Return the number of bytes written.

   An existing file of the same name is overwritten.

   New in version 3.5

### Reading directories

**`Path.iterdir()`**

   When the path points to a directory, yield path objects of the directory
   contents:

```python
>>> p = Path('docs')
>>> for child in p.iterdir(): child
...
PosixPath('docs/conf.py')
PosixPath('docs/_templates')
PosixPath('docs/make.bat')
PosixPath('docs/index.rst')
PosixPath('docs/_build')
PosixPath('docs/_static')
PosixPath('docs/Makefile')
```

   The children are yielded in arbitrary order, and the special entries
   `'.'` and `'..'` are not included.  If a file is removed from or added
   to the directory after creating the iterator, it is unspecified whether
   a path object for that file is included.

   If the path is not a directory or otherwise inaccessible, `OSError` is
   raised.

**`Path.glob(pattern, *, case_sensitive=None, recurse_symlinks=False)`**

   Glob the given relative *pattern* in the directory represented by this path,
   yielding all matching files (of any kind):

```python
>>> sorted(Path('.').glob('*.py'))
[PosixPath('pathlib.py'), PosixPath('setup.py'), PosixPath('test_pathlib.py')]
>>> sorted(Path('.').glob('*/*.py'))
[PosixPath('docs/conf.py')]
>>> sorted(Path('.').glob('**/*.py'))
[PosixPath('build/lib/pathlib.py'),
 PosixPath('docs/conf.py'),
 PosixPath('pathlib.py'),
 PosixPath('setup.py'),
 PosixPath('test_pathlib.py')]
```

   **Note:**
      The paths are returned in no particular order.
      If you need a specific order, sort the results.

   **See also:**
      `pathlib-pattern-language` documentation.

   By default, or when the *case_sensitive* keyword-only argument is set to
   `None`, this method matches paths using platform-specific casing rules:
   typically, case-sensitive on POSIX, and case-insensitive on Windows.
   Set *case_sensitive* to `True` or `False` to override this behaviour.

   By default, or when the *recurse_symlinks* keyword-only argument is set to
   `False`, this method follows symlinks except when expanding "`**`"
   wildcards. Set *recurse_symlinks* to `True` to always follow symlinks.

   **Note:**
      Any `OSError` exceptions raised from scanning the filesystem are
      suppressed. This includes `PermissionError` when accessing
      directories without read permission.

   Changed in version 3.12
      The *case_sensitive* parameter was added.

   Changed in version 3.13
      The *recurse_symlinks* parameter was added.

   Changed in version 3.13
      The *pattern* parameter accepts a `path-like object`.

   Changed in version 3.13
      Any `OSError` exceptions raised from scanning the filesystem are
      suppressed. In previous versions, such exceptions are suppressed in many
      cases, but not all.

**`Path.rglob(pattern, *, case_sensitive=None, recurse_symlinks=False)`**

   Glob the given relative *pattern* recursively.  This is like calling
   `Path.glob` with "`**/`" added in front of the *pattern*.

   **Note:**
      The paths are returned in no particular order.
      If you need a specific order, sort the results.

   **Note:**
      Any `OSError` exceptions raised from scanning the filesystem are
      suppressed. This includes `PermissionError` when accessing
      directories without read permission.

   **See also:**
      `pathlib-pattern-language` and `Path.glob` documentation.

   Changed in version 3.12
      The *case_sensitive* parameter was added.

   Changed in version 3.13
      The *recurse_symlinks* parameter was added.

   Changed in version 3.13
      The *pattern* parameter accepts a `path-like object`.

**`Path.walk(top_down=True, on_error=None, follow_symlinks=False)`**

   Generate the file names in a directory tree by walking the tree
   either top-down or bottom-up.

   For each directory in the directory tree rooted at *self* (including
   *self* but excluding '.' and '..'), the method yields a 3-tuple of
   `(dirpath, dirnames, filenames)`.

   *dirpath* is a `Path` to the directory currently being walked,
   *dirnames* is a list of strings for the names of subdirectories in *dirpath*
   (excluding `'.'` and `'..'`), and *filenames* is a list of strings for
   the names of the non-directory files in *dirpath*. To get a full path
   (which begins with *self*) to a file or directory in *dirpath*, do
   `dirpath / name`. Whether or not the lists are sorted is file
   system-dependent.

   If the optional argument *top_down* is true (which is the default), the triple for a
   directory is generated before the triples for any of its subdirectories
   (directories are walked top-down).  If *top_down* is false, the triple
   for a directory is generated after the triples for all of its subdirectories
   (directories are walked bottom-up). No matter the value of *top_down*, the
   list of subdirectories is retrieved before the triples for the directory and
   its subdirectories are walked.

   When *top_down* is true, the caller can modify the *dirnames* list in-place
   (for example, using `del` or slice assignment), and `Path.walk`
   will only recurse into the subdirectories whose names remain in *dirnames*.
   This can be used to prune the search, or to impose a specific order of visiting,
   or even to inform `Path.walk` about directories the caller creates or
   renames before it resumes `Path.walk` again. Modifying *dirnames* when
   *top_down* is false has no effect on the behavior of `Path.walk` since the
   directories in *dirnames* have already been generated by the time *dirnames*
   is yielded to the caller.

   By default, errors from `os.scandir` are ignored.  If the optional
   argument *on_error* is specified, it should be a callable; it will be
   called with one argument, an `OSError` instance. The callable can handle the
   error to continue the walk or re-raise it to stop the walk. Note that the
   filename is available as the `filename` attribute of the exception object.

   By default, `Path.walk` does not follow symbolic links, and instead adds them
   to the *filenames* list. Set *follow_symlinks* to true to resolve symlinks
   and place them in *dirnames* and *filenames* as appropriate for their targets, and
   consequently visit directories pointed to by symlinks (where supported).

   **Note:**

      Be aware that setting *follow_symlinks* to true can lead to infinite
      recursion if a link points to a parent directory of itself. `Path.walk`
      does not keep track of the directories it has already visited.

   **Note:**
      `Path.walk` assumes the directories it walks are not modified during
      execution. For example, if a directory from *dirnames* has been replaced
      with a symlink and *follow_symlinks* is false, `Path.walk` will
      still try to descend into it. To prevent such behavior, remove directories
      from *dirnames* as appropriate.

   **Note:**

      Unlike `os.walk`, `Path.walk` lists symlinks to directories in
      *filenames* if *follow_symlinks* is false.

   This example displays the number of bytes used by all files in each directory,
   while ignoring `__pycache__` directories:

```python
from pathlib import Path
for root, dirs, files in Path("cpython/Lib/concurrent").walk(on_error=print):
  print(
      root,
      "consumes",
      sum((root / file).stat().st_size for file in files),
      "bytes in",
      len(files),
      "non-directory files"
  )
  if '__pycache__' in dirs:
        dirs.remove('__pycache__')
```

   This next example is a simple implementation of `shutil.rmtree`.
   Walking the tree bottom-up is essential as `rmdir` doesn't allow
   deleting a directory before it is empty:

```python
# Delete everything reachable from the directory "top".
# CAUTION:  This is dangerous! For example, if top == Path('/'),
# it could delete all of your files.
for root, dirs, files in top.walk(top_down=False):
    for name in files:
        (root / name).unlink()
    for name in dirs:
        (root / name).rmdir()
```

   New in version 3.12

### Creating files and directories

**`Path.touch(mode=0o666, exist_ok=True)`**

   Create a file at this given path.  If *mode* is given, it is combined
   with the process's `umask` value to determine the file mode and access
   flags.  If the file already exists, the function succeeds when *exist_ok*
   is true (and its modification time is updated to the current time),
   otherwise `FileExistsError` is raised.

   **See also:**
      The `Path.open`, `Path.write_text` and
      `Path.write_bytes` methods are often used to create files.

**`Path.mkdir(mode=0o777, parents=False, exist_ok=False, *, \`**

                       parent_mode=None)

   Create a new directory at this given path.  If *mode* is given, it is
   combined with the process's `umask` value to determine the file mode
   and access flags.  If the path already exists, `FileExistsError`
   is raised.

   If *parents* is true, any missing parents of this path are created
   as needed; they are created with the default permissions without taking
   *mode* into account (mimicking the POSIX `mkdir -p` command).

   If *parent_mode* is not `None`, it is used as the mode for any
   newly-created, intermediate-level directories when *parents* is true.
   Like *mode*, it is combined with the process's `umask` value.
   Otherwise, intermediate directories are created with the default
   permissions (also subject to the umask).

   If *parents* is false (the default), a missing parent raises
   `FileNotFoundError`.

   If *exist_ok* is false (the default), `FileExistsError` is
   raised if the target directory already exists.

   If *exist_ok* is true, `FileExistsError` will not be raised unless the given
   path already exists in the file system and is not a directory (same
   behavior as the POSIX `mkdir -p` command).

   Changed in version 3.5
      The *exist_ok* parameter was added.

   New in version 3.15
      The *parent_mode* parameter.

**`Path.symlink_to(target, target_is_directory=False)`**

   Make this path a symbolic link pointing to *target*.

   On Windows, a symlink represents either a file or a directory, and does not
   morph to the target dynamically.  If the target is present, the type of the
   symlink will be created to match. Otherwise, the symlink will be created
   as a directory if *target_is_directory* is true or a file symlink (the
   default) otherwise.  On non-Windows platforms, *target_is_directory* is ignored.

```python
>>> p = Path('mylink')
>>> p.symlink_to('setup.py')
>>> p.resolve()
PosixPath('/home/antoine/pathlib/setup.py')
>>> p.stat().st_size
956
>>> p.lstat().st_size
8
```

   **Note:**
      The order of arguments (link, target) is the reverse
      of `os.symlink`'s.

   Changed in version 3.13
      Raises `UnsupportedOperation` if `os.symlink` is not
      available. In previous versions, `NotImplementedError` was raised.

**`Path.hardlink_to(target)`**

   Make this path a hard link to the same file as *target*.

   **Note:**
      The order of arguments (link, target) is the reverse
      of `os.link`'s.

   New in version 3.10

   Changed in version 3.13
      Raises `UnsupportedOperation` if `os.link` is not
      available. In previous versions, `NotImplementedError` was raised.

### Copying, moving and deleting

**`Path.copy(target, *, follow_symlinks=True, preserve_metadata=False)`**

   Copy this file or directory tree to the given *target*, and return a new
   `Path` instance pointing to *target*.

   If the source is a file, the target will be replaced if it is an existing
   file. If the source is a symlink and *follow_symlinks* is true (the
   default), the symlink's target is copied. Otherwise, the symlink is
   recreated at the destination.

   If *preserve_metadata* is false (the default), only directory structures
   and file data are guaranteed to be copied. Set *preserve_metadata* to true
   to ensure that file and directory permissions, flags, last access and
   modification times, and extended attributes are copied where supported.
   This argument has no effect when copying files on Windows (where
   metadata is always preserved).

   **Note:**
      Where supported by the operating system and file system, this method
      performs a lightweight copy, where data blocks are only copied when
      modified. This is known as copy-on-write.

   New in version 3.14

**`Path.copy_into(target_dir, *, follow_symlinks=True, \`**

                           preserve_metadata=False)

   Copy this file or directory tree into the given *target_dir*, which should
   be an existing directory. Other arguments are handled identically to
   `Path.copy`. Returns a new `Path` instance pointing to the
   copy.

   New in version 3.14

**`Path.rename(target)`**

   Rename this file or directory to the given *target*, and return a new
   `Path` instance pointing to *target*.  On Unix, if *target* exists
   and is a file, it will be replaced silently if the user has permission.
   On Windows, if *target* exists, `FileExistsError` will be raised.
   *target* can be either a string or another path object:

```python
>>> p = Path('foo')
>>> p.open('w').write('some text')
9
>>> target = Path('bar')
>>> p.rename(target)
PosixPath('bar')
>>> target.open().read()
'some text'
```

   The target path may be absolute or relative. Relative paths are interpreted
   relative to the current working directory, *not* the directory of the
   `Path` object.

   It is implemented in terms of `os.rename` and gives the same guarantees.

   Changed in version 3.8
      Added return value, return the new `Path` instance.

**`Path.replace(target)`**

   Rename this file or directory to the given *target*, and return a new
   `Path` instance pointing to *target*.  If *target* points to an
   existing file or empty directory, it will be unconditionally replaced.

   The target path may be absolute or relative. Relative paths are interpreted
   relative to the current working directory, *not* the directory of the
   `Path` object.

   Changed in version 3.8
      Added return value, return the new `Path` instance.

**`Path.move(target)`**

   Move this file or directory tree to the given *target*, and return a new
   `Path` instance pointing to *target*.

   If the *target* doesn't exist it will be created. If both this path and the
   *target* are existing files, then the target is overwritten. If both paths
   point to the same file or directory, or the *target* is a non-empty
   directory, then `OSError` is raised.

   If both paths are on the same filesystem, the move is performed with
   `os.replace`. Otherwise, this path is copied (preserving metadata and
   symlinks) and then deleted.

   New in version 3.14

**`Path.move_into(target_dir)`**

   Move this file or directory tree into the given *target_dir*, which should
   be an existing directory. Returns a new `Path` instance pointing to
   the moved path.

   New in version 3.14

**`Path.unlink(missing_ok=False)`**

   Remove this file or symbolic link.  If the path points to a directory,
   use `Path.rmdir` instead.

   If *missing_ok* is false (the default), `FileNotFoundError` is
   raised if the path does not exist.

   If *missing_ok* is true, `FileNotFoundError` exceptions will be
   ignored (same behavior as the POSIX `rm -f` command).

   Changed in version 3.8
      The *missing_ok* parameter was added.

**`Path.rmdir()`**

   Remove this directory.  The directory must be empty.

### Permissions and ownership

**`Path.owner(*, follow_symlinks=True)`**

   Return the name of the user owning the file. `KeyError` is raised
   if the file's user identifier (UID) isn't found in the system database.

   This method normally follows symlinks; to get the owner of the symlink, add
   the argument `follow_symlinks=False`.

   Changed in version 3.13
      Raises `UnsupportedOperation` if the `pwd` module is not
      available. In earlier versions, `NotImplementedError` was raised.

   Changed in version 3.13
      The *follow_symlinks* parameter was added.

**`Path.group(*, follow_symlinks=True)`**

   Return the name of the group owning the file. `KeyError` is raised
   if the file's group identifier (GID) isn't found in the system database.

   This method normally follows symlinks; to get the group of the symlink, add
   the argument `follow_symlinks=False`.

   Changed in version 3.13
      Raises `UnsupportedOperation` if the `grp` module is not
      available. In earlier versions, `NotImplementedError` was raised.

   Changed in version 3.13
      The *follow_symlinks* parameter was added.

**`Path.chmod(mode, *, follow_symlinks=True)`**

   Change the file mode and permissions, like `os.chmod`.

   This method normally follows symlinks. Some Unix flavours support changing
   permissions on the symlink itself; on these platforms you may add the
   argument `follow_symlinks=False`, or use `Path.lchmod`.

```python
>>> p = Path('setup.py')
>>> p.stat().st_mode
33277
>>> p.chmod(0o444)
>>> p.stat().st_mode
33060
```

   Changed in version 3.10
      The *follow_symlinks* parameter was added.

**`Path.lchmod(mode)`**

   Like `Path.chmod` but, if the path points to a symbolic link, the
   symbolic link's mode is changed rather than its target's.

---
Source: Python documentation, https://docs.python.org/3/library/pathlib.html. Licence: PSF License 2, examples 0BSD.
