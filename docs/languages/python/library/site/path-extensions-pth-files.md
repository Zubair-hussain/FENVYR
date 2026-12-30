# site --- Site-specific configuration hook: Path extensions (.pth files)

`{name}.pth` contains additional items (one per line) to be appended to
`sys.path`.  Items that name non-existing directories are never added to
`sys.path`, and no check is made that the item refers to a directory rather
than a file.  No item is added to `sys.path` more than once.  Blank lines
and lines beginning with `#` are skipped.

For backward compatibility, lines starting with `import` (followed by space
or tab) are executed with `exec`.

Changed in version 3.13

   The `.pth` files are now decoded by UTF-8 at first and then by the
   `locale encoding` if it fails.

Changed in version 3.15

   `.pth` file lines starting with `import` are deprecated.  During
   the deprecation period, such lines are still executed (except in the case
   below), but a diagnostic message is emitted only when the `-v` flag
   is given.

   `import` lines in `{name}.pth` are silently ignored when a
   `matching` `{name}.start` file exists.

   Errors on individual lines no longer abort processing of the rest of the
   file.  Each error is reported and the remaining lines continue to be
   processed.

   Decoding `{name}.pth` files in any encoding other than `utf-8-sig`
   is deprecated in Python 3.15, and support for decoding from the locale
   encoding will be removed in Python 3.20.

   `import` lines in `{name}.pth` files are deprecated and will be
   silently ignored in Python 3.18 and 3.19.  In Python 3.20 a warning will be
   produced for `import` lines in `{name}.pth` files.

---
Source: Python documentation, https://docs.python.org/3/library/site.html. Licence: PSF License 2, examples 0BSD.
