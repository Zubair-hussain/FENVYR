# readline --- GNU readline interface: Init file

The following functions relate to the init file and user configuration:

**`parse_and_bind(string)`**

   Execute the init line provided in the *string* argument. This calls
   `rl_parse_and_bind` in the underlying library.

**`read_init_file([filename])`**

   Execute a readline initialization file. The default filename is the last filename
   used. This calls `rl_read_init_file` in the underlying library.
   It raises an `auditing event` `open` with the file name
   if given, and `"<readline_init_file>"` otherwise, regardless of
   which file the library resolves.

   Changed in version 3.14
      The auditing event was added.

---
Source: Python documentation, https://docs.python.org/3/library/readline.html. Licence: PSF License 2, examples 0BSD.
