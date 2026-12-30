# pathlib --- Object-oriented filesystem paths: Comparison to the os and os.path modules

pathlib implements path operations using `PurePath` and `Path`
objects, and so it's said to be *object-oriented*. On the other hand, the
`os` and `os.path` modules supply functions that work with low-level
`str` and `bytes` objects, which is a more *procedural* approach. Some
users consider the object-oriented style to be more readable.

Many functions in `os` and `os.path` support `bytes` paths and
`paths relative to directory descriptors`. These features aren't
available in pathlib.

Python's `str` and `bytes` types, and portions of the `os` and
`os.path` modules, are written in C and are very speedy. pathlib is
written in pure Python and is often slower, but rarely slow enough to matter.

pathlib's path normalization is slightly more opinionated and consistent than
`os.path`. For example, whereas `os.path.abspath` eliminates
"`..`" segments from a path, which may change its meaning if symlinks are
involved, `Path.absolute` preserves these segments for greater safety.

pathlib's path normalization may render it unsuitable for some applications:

1. pathlib normalizes `Path("my_folder/")` to `Path("my_folder")`, which
   changes a path's meaning when supplied to various operating system APIs and
   command-line utilities. Specifically, the absence of a trailing separator
   may allow the path to be resolved as either a file or directory, rather
   than a directory only.
2. pathlib normalizes `Path("./my_program")` to `Path("my_program")`,
   which changes a path's meaning when used as an executable search path, such
   as in a shell or when spawning a child process. Specifically, the absence
   of a separator in the path may force it to be looked up in `PATH`
   rather than the current directory.

As a consequence of these differences, pathlib is not a drop-in replacement
for `os.path`.

### Corresponding tools

Below is a table mapping various `os` functions to their corresponding
`PurePath`/`Path` equivalent.

=====================================   ==============================================
`os` and `os.path`            `pathlib`
=====================================   ==============================================
`os.path.dirname`                 `PurePath.parent`
`os.path.basename`                `PurePath.name`
`os.path.splitext`                `PurePath.stem`, `PurePath.suffix`
`os.path.join`                    `PurePath.joinpath`
`os.path.isabs`                   `PurePath.is_absolute`
`os.path.relpath`                 `PurePath.relative_to` [1]_
`os.path.expanduser`              `Path.expanduser` [2]_
`os.path.realpath`                `Path.resolve`
`os.path.abspath`                 `Path.absolute` [3]_
`os.path.exists`                  `Path.exists`
`os.path.isfile`                  `Path.is_file`
`os.path.isdir`                   `Path.is_dir`
`os.path.islink`                  `Path.is_symlink`
`os.path.isjunction`              `Path.is_junction`
`os.path.ismount`                 `Path.is_mount`
`os.path.samefile`                `Path.samefile`
`os.getcwd`                       `Path.cwd`
`os.stat`                         `Path.stat`
`os.lstat`                        `Path.lstat`
`os.listdir`                      `Path.iterdir`
`os.walk`                         `Path.walk` [4]_
`os.mkdir`, `os.makedirs`   `Path.mkdir`
`os.link`                         `Path.hardlink_to`
`os.symlink`                      `Path.symlink_to`
`os.readlink`                     `Path.readlink`
`os.rename`                       `Path.rename`
`os.replace`                      `Path.replace`
`os.remove`, `os.unlink`    `Path.unlink`
`os.rmdir`                        `Path.rmdir`
`os.chmod`                        `Path.chmod`
`os.lchmod`                       `Path.lchmod`
=====================================   ==============================================

---
Source: Python documentation, https://docs.python.org/3/library/pathlib.html. Licence: PSF License 2, examples 0BSD.
