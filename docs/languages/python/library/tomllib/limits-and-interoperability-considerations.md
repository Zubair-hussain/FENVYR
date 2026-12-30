# tomllib --- Parse TOML files: Limits and interoperability considerations

`tomllib` places some limits on the documents it can handle,
and it preserves details that other TOML parsers are allowed to ignore.
When writing portable TOML files, only use features that are
guaranteed or recommended by the standard.

The implementation details listed here may change in future versions of Python.

Tables/dicts
   The TOML spec does not guarantee key/value pairs in TOML documents and
   tables to be in any specific order.

   **CPython detail:**
      `tomllib` loads dictionary entries in the order they appear in
      the source.

Integers
   TOML recommends supporting integers in `range(-2**63, 2**63)`.

   **CPython detail:**
      `tomllib` uses `Python's limit on integer string conversion`.

Floats
   TOML recommends supporting at least IEEE 754 binary64 values,
   which means that numbers with more than 15 significant decimal digits
   are likely to be rounded.

   **CPython detail:**
      `tomllib` uses Python `float` by default;
      on many common platforms this is the recommended binary64.
      See `sys.float_info` for details.

Nesting limit
   TOML 1.1.0 does not recommend a limit on how deeply arrays and tables
   may be nested inside one another.
   (A limit of 100 has been proposed for a future version of TOML.)

   **CPython detail:**
      In `tomllib`, the nesting level is mainly limited by Python's
      `recursion limit`.
      Note that code that calls `tomllib` may contribute to the limit.

---
Source: Python documentation, https://docs.python.org/3/library/tomllib.html. Licence: PSF License 2, examples 0BSD.
