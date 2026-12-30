# mimetypes --- Map filenames to MIME types: Command-line usage

The `mimetypes` module can be executed as a script from the command line.

```sh
python -m mimetypes [-h] [-e] [-l] type [type ...]
```

The following options are accepted:

**`-h`**

               --help

   Show the help message and exit.

**`-e`**

               --extension

   Guess extension instead of type.

**`-l`**

               --lenient

   Additionally search for some common, but non-standard types.

By default the script converts MIME types to file extensions.
However, if `--extension` is specified,
it converts file extensions to MIME types.

For each `type` entry, the script writes a line into the standard output
stream. If an unknown type occurs, it writes an error message into the
standard output stream and exits with the return code `1`.

---
Source: Python documentation, https://docs.python.org/3/library/mimetypes.html. Licence: PSF License 2, examples 0BSD.
