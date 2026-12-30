# random --- Generate pseudo-random numbers: Command-line usage

New in version 3.13

The `random` module can be executed from the command line.

```sh
python -m random [-h] [-c CHOICE [CHOICE ...] | -i N | -f N] [input ...]
```

The following options are accepted:

**`-h, --help`**

   Show the help message and exit.

**`-c CHOICE [CHOICE ...]`**

            --choice CHOICE [CHOICE ...]

   Print a random choice, using `choice`.

**`-i <N>`**

            --integer <N>

   Print a random integer between 1 and N inclusive, using `randint`.

**`-f <N>`**

            --float <N>

   Print a random floating-point number between 0 and N inclusive,
   using `uniform`.

If no options are given, the output depends on the input:

* String or multiple: same as `--choice`.
* Integer: same as `--integer`.
* Float: same as `--float`.

---
Source: Python documentation, https://docs.python.org/3/library/random.html. Licence: PSF License 2, examples 0BSD.
