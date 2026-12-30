# readline --- GNU readline interface: Startup hooks

**`set_startup_hook([function])`**

   Set or remove the function invoked by the `rl_startup_hook`
   callback of the underlying library.  If *function* is specified, it will
   be used as the new hook function; if omitted or `None`, any function
   already installed is removed.  The hook is called with no
   arguments just before readline prints the first prompt.

**`set_pre_input_hook([function])`**

   Set or remove the function invoked by the `rl_pre_input_hook`
   callback of the underlying library.  If *function* is specified, it will
   be used as the new hook function; if omitted or `None`, any
   function already installed is removed.  The hook is called
   with no arguments after the first prompt has been printed and just before
   readline starts reading input characters.  This function only exists
   if Python was compiled for a version of the library that supports it.

**`get_pre_input_hook()`**

   Get the current pre-input hook function, or `None` if no pre-input hook
   function has been set.  This function only exists if Python was compiled
   for a version of the library that supports it.

   New in version 3.15

---
Source: Python documentation, https://docs.python.org/3/library/readline.html. Licence: PSF License 2, examples 0BSD.
