# tarfile --- Read and write tar archive files: Command-Line Interface

New in version 3.4

The `tarfile` module provides a simple command-line interface to interact
with tar archives.

If you want to create a new tar archive, specify its name after the `-c`
option and then list the filename(s) that should be included:

```shell-session
$ python -m tarfile -c monty.tar  spam.txt eggs.txt
```

Passing a directory is also acceptable:

```shell-session
$ python -m tarfile -c monty.tar life-of-brian_1979/
```

If you want to extract a tar archive into the current directory, use
the `-e` option:

```shell-session
$ python -m tarfile -e monty.tar
```

You can also extract a tar archive into a different directory by passing the
directory's name:

```shell-session
$ python -m tarfile -e monty.tar  other-dir/
```

For a list of the files in a tar archive, use the `-l` option:

```shell-session
$ python -m tarfile -l monty.tar
```

### Command-line options

**`-l <tarfile>`**

            --list <tarfile>

   List files in a tarfile.

**`-c <tarfile> <source1> ... <sourceN>`**

            --create <tarfile> <source1> ... <sourceN>

   Create tarfile from source files.

**`-e <tarfile> [<output_dir>]`**

            --extract <tarfile> [<output_dir>]

   Extract tarfile into the current directory if *output_dir* is not specified.

**`-t <tarfile>`**

            --test <tarfile>

   Test whether the tarfile is valid or not.

**`-v, --verbose`**

   Verbose output.

**`--filter <filtername>`**

   Specifies the *filter* for `--extract`.
   See `tarfile-extraction-filter` for details.
   Only string names are accepted (that is, `fully_trusted`, `tar`,
   and `data`).

---
Source: Python documentation, https://docs.python.org/3/library/tarfile.html. Licence: PSF License 2, examples 0BSD.
