# zipfile --- Work with ZIP archives: Command-line interface

The `zipfile` module provides a simple command-line interface to interact
with ZIP archives.

If you want to create a new ZIP archive, specify its name after the `-c`
option and then list the filename(s) that should be included:

```shell-session
$ python -m zipfile -c monty.zip spam.txt eggs.txt
```

Passing a directory is also acceptable:

```shell-session
$ python -m zipfile -c monty.zip life-of-brian_1979/
```

If you want to extract a ZIP archive into the specified directory, use
the `-e` option:

```shell-session
$ python -m zipfile -e monty.zip target-dir/
```

For a list of the files in a ZIP archive, use the `-l` option:

```shell-session
$ python -m zipfile -l monty.zip
```

### Command-line options

**`-l <zipfile>`**

            --list <zipfile>

   List files in a zipfile.

**`-c <zipfile> <source1> ... <sourceN>`**

            --create <zipfile> <source1> ... <sourceN>

   Create zipfile from source files.

**`-e <zipfile> <output_dir>`**

            --extract <zipfile> <output_dir>

   Extract zipfile into target directory.

**`-t <zipfile>`**

            --test <zipfile>

   Test whether the zipfile is valid or not.

**`--metadata-encoding <encoding>`**

   Specify encoding of member names for `-l`, `-e` and

   New in version 3.11

---
Source: Python documentation, https://docs.python.org/3/library/zipfile.html. Licence: PSF License 2, examples 0BSD.
