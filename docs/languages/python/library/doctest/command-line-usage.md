# doctest --- Test interactive Python examples: Command-line Usage

The `doctest` module can be invoked as a script from the command line:

```bash
python -m doctest [-v] [-o OPTION] [-f] file [file ...]
```

**`-v, --verbose`**

   Detailed report of all examples tried is printed to standard output,
   along with assorted summaries at the end:

```python
python -m doctest -v example.py
```

   This will import `example.py` as a standalone module and run
   `testmod` on it. Note that this may not work correctly if the
   file is part of a package and imports other submodules from that package.

   If the file name does not end with `.py`, `doctest` infers
   that it must be run with `testfile` instead:

```python
python -m doctest -v example.txt
```

**`-o, --option <option>`**

   Option flags control various aspects of doctest's behavior, see section
   `doctest-options`.

   New in version 3.4

**`-f, --fail-fast`**

   This is shorthand for `-o FAIL_FAST`.

   New in version 3.4

---
Source: Python documentation, https://docs.python.org/3/library/doctest.html. Licence: PSF License 2, examples 0BSD.
