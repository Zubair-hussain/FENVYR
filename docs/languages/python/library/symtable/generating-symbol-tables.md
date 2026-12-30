# symtable --- Access to the compiler's symbol tables: Generating Symbol Tables

**`symtable(code, filename, compile_type, *, module=None)`**

   Return the toplevel `SymbolTable` for the Python source *code*.
   *code* can be a string, a bytes object, or an AST object,
   as for the builtin `compile`.
   *filename* is the name of the file containing the code.  *compile_type* is
   like the *mode* argument to `compile`.
   The optional argument *module* specifies the module name.
   It is needed to unambiguous `filter` syntax warnings
   by module name.

   New in version 3.15
      Added the *module* parameter.

   Changed in version 3.16
      *code* can now be an AST object.

---
Source: Python documentation, https://docs.python.org/3/library/symtable.html. Licence: PSF License 2, examples 0BSD.
