# tokenize --- Tokenizer for Python source

**`tokenize`**

**Source code:** `Lib/tokenize.py`

--------------

The `tokenize` module provides a lexical scanner for Python source code,
implemented in Python.  The scanner in this module returns comments as tokens
as well, making it useful for implementing "pretty-printers", including
colorizers for on-screen displays.

To simplify token stream handling, all `operator` and
`delimiter` tokens and `Ellipsis` are returned using
the generic `token.OP` token type.
The `TokenInfo.exact_type` property gives the exact token type.

**Warning:**

   Note that the functions in this module are only designed to parse
   syntactically valid Python code (code that does not raise when parsed
   using `ast.parse`).  The behavior of the functions in this module is
   **undefined** when providing invalid Python code and it can change at any
   point.

---
Source: Python documentation, https://docs.python.org/3/library/tokenize.html. Licence: PSF License 2, examples 0BSD.
