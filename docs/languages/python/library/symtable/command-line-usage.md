# symtable --- Access to the compiler's symbol tables: Command-Line Usage

New in version 3.13

The `symtable` module can be executed as a script from the command line.

```sh
python -m symtable [infile...]
```

Symbol tables are generated for the specified Python source files and
dumped to stdout.
If no input file is specified, the content is read from stdin.

---
Source: Python documentation, https://docs.python.org/3/library/symtable.html. Licence: PSF License 2, examples 0BSD.
