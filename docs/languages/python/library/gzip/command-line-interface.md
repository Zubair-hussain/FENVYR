# gzip --- Support for gzip files: Command-line interface

The `gzip` module provides a simple command line interface to compress or
decompress files.

Once executed the `gzip` module keeps the input file(s).

Changed in version 3.8

   Add a new command line interface with a usage.
   By default, when you will execute the CLI, the default compression level is 6.

Changed in version 3.16

   An existing output file is removed and created anew instead of being
   opened for writing, so a symbolic link at that name is replaced rather
   than followed.  Like `gzip`, the output file is created with the
   permission bits of the input file.

### Command-line options

**`file`**

   If *file* is not specified, read from `sys.stdin`.

**`--fast`**

   Indicates the fastest compression method (less compression).

**`--best`**

   Indicates the slowest compression method (best compression).

**`-d, --decompress`**

   Decompress the given file.

**`-h, --help`**

   Show the help message.

---
Source: Python documentation, https://docs.python.org/3/library/gzip.html. Licence: PSF License 2, examples 0BSD.
