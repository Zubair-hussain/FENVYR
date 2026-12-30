# tokenize --- Tokenizer for Python source: Command-line usage

New in version 3.3

The `tokenize` module can be executed as a script from the command line.
It is as simple as:

```sh
python -m tokenize [-e] [filename.py]
```

The following options are accepted:

**`-h, --help`**

   show this help message and exit

**`-e, --exact`**

   display token names using the exact type

If `filename.py` is specified its contents are tokenized to stdout.
Otherwise, tokenization is performed on stdin.

New in version 3.15
   Output is in color by default and can be
   `controlled using environment variables`.

---
Source: Python documentation, https://docs.python.org/3/library/tokenize.html. Licence: PSF License 2, examples 0BSD.
