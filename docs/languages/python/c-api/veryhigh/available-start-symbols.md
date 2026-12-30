# The Very High Level Layer: Available start symbols

**`int Py_eval_input`**

   The start symbol from the Python grammar for isolated expressions; for use with
   `Py_CompileString`.

**`int Py_file_input`**

   The start symbol from the Python grammar for sequences of statements as read
   from a file or other source; for use with `Py_CompileString`.  This is
   the symbol to use when compiling arbitrarily long Python source code.

**`int Py_single_input`**

   The start symbol from the Python grammar for a single statement; for use with
   `Py_CompileString`. This is the symbol used for the interactive
   interpreter loop.

**`int Py_func_type_input`**

   The start symbol from the Python grammar for a function type; for use with
   `Py_CompileString`. This is used to parse "signature type comments"
   from `484`.

   This requires the `PyCF_ONLY_AST` flag to be set.

   **See also:**
      * `ast.FunctionType`
      * `484`

   New in version 3.8

---
Source: Python documentation, https://docs.python.org/3/c-api/veryhigh.html. Licence: PSF License 2, examples 0BSD.
