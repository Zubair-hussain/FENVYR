# platform ---  Access to underlying platform's identifying data: Command-line usage

`platform` can also be invoked directly using the `-m`
switch of the interpreter:

```python
python -m platform [--terse] [--nonaliased] [{nonaliased,terse} ...]
```

The following options are accepted:

**`--terse`**

   Print terse information about the platform. This is equivalent to
   calling `platform.platform` with the *terse* argument set to `True`.

**`--nonaliased`**

   Print platform information without system/OS name aliasing. This is
   equivalent to calling `platform.platform` with the *aliased* argument
   set to `True`.

You can also pass one or more positional arguments (`terse`, `nonaliased`)
to explicitly control the output format. These behave similarly to their
corresponding options.

---
Source: Python documentation, https://docs.python.org/3/library/platform.html. Licence: PSF License 2, examples 0BSD.
