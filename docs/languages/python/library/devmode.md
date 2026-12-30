# Python Development Mode

New in version 3.7

The Python Development Mode introduces additional runtime checks that are too
expensive to be enabled by default. It should not be more verbose than the
default if the code is correct; new warnings are only emitted when an issue is
detected.

It can be enabled using the `-X dev` command line option or by
setting the `PYTHONDEVMODE` environment variable to `1`.

See also `Python debug build`.

---
Source: Python documentation, https://docs.python.org/3/library/devmode.html. Licence: PSF License 2, examples 0BSD.
