# io --- Core tools for working with streams: Text encoding

The default encoding of `TextIOWrapper` and `open` is UTF-8.
If `Python UTF-8 Mode` is disabled, the default encoding
is locale-specific (`locale.getencoding`).

**See also:**

   `utf8-mode`
      Python UTF-8 Mode ignores the locale encoding and forces the use
      of UTF-8.

   `686`
      Python 3.15 made `utf8-mode` the default.

### Opt-in EncodingWarning

New in version 3.10
   See `597` for more details.

To find where the default encoding is used, you can enable
the `-X warn_default_encoding` command line option or set the
`PYTHONWARNDEFAULTENCODING` environment variable, which will
emit an `EncodingWarning` when the default encoding is used.

If you are providing an API that uses `open` or
`TextIOWrapper` and passes `encoding=None` as a parameter, you
can use `text_encoding` so that callers of the API will emit an
`EncodingWarning` if they don't pass an `encoding`. However,
please consider using UTF-8 by default (i.e. `encoding="utf-8"`) for
new APIs.

---
Source: Python documentation, https://docs.python.org/3/library/io.html. Licence: PSF License 2, examples 0BSD.
