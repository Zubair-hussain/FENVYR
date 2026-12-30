# dis --- Disassembler for Python bytecode: Command-line interface

The `dis` module can be invoked as a script from the command line:

```sh
python -m dis [-h] [-C] [-O] [-P] [-S] [infile]
```

The following options are accepted:

**`-h, --help`**

   Display usage and exit.

**`-C, --show-caches`**

   Show inline caches.

   New in version 3.13

**`-O, --show-offsets`**

   Show offsets of instructions.

   New in version 3.13

**`-P, --show-positions`**

   Show positions of instructions in the source code.

   New in version 3.14

**`-S, --specialized`**

   Show specialized bytecode.

   New in version 3.14

If `infile` is specified, its disassembled code will be written to stdout.
Otherwise, disassembly is performed on compiled source code received from stdin.

---
Source: Python documentation, https://docs.python.org/3/library/dis.html. Licence: PSF License 2, examples 0BSD.
