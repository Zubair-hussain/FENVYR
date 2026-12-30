# readline --- GNU readline interface: Completion

The following functions relate to implementing a custom word completion
function.  This is typically operated by the Tab key, and can suggest and
automatically complete a word being typed.  By default, Readline is set up
to be used by `rlcompleter` to complete Python identifiers for
the interactive interpreter.  If the `readline` module is to be used
with a custom completer, a different set of word delimiters should be set.

**`set_completer([function])`**

   Set or remove the completer function.  If *function* is specified, it will be
   used as the new completer function; if omitted or `None`, any completer
   function already installed is removed.  The completer function is called as
   `function(text, state)`, for *state* in `0`, `1`, `2`, ..., until it
   returns a non-string value.  It should return the next possible completion
   starting with *text*.

   The installed completer function is invoked by the *entry_func* callback
   passed to `rl_completion_matches` in the underlying library.
   The *text* string comes from the first parameter to the
   `rl_attempted_completion_function` callback of the
   underlying library.

**`get_completer()`**

   Get the completer function, or `None` if no completer function has been set.

**`get_completion_type()`**

   Get the type of completion being attempted.  This returns the
   `rl_completion_type` variable in the underlying library as
   an integer.

**`get_begidx()`**

              get_endidx()

   Get the beginning or ending index of the completion scope.
   These indexes are the *start* and *end* arguments passed to the
   `rl_attempted_completion_function` callback of the
   underlying library.  The values may be different in the same
   input editing scenario based on the underlying C readline implementation.
   Ex: libedit is known to behave differently than libreadline.

**`set_completer_delims(string)`**

              get_completer_delims()

   Set or get the word delimiters for completion.  These determine the
   start of the word to be considered for completion (the completion scope).
   These functions access the `rl_completer_word_break_characters`
   variable in the underlying library.

**`set_completion_display_matches_hook([function])`**

   Set or remove the completion display function.  If *function* is
   specified, it will be used as the new completion display function;
   if omitted or `None`, any completion display function already
   installed is removed.  This sets or clears the
   `rl_completion_display_matches_hook` callback in the
   underlying library.  The completion display function is called as
   `function(substitution, [matches], longest_match_length)` once
   each time matches need to be displayed.

---
Source: Python documentation, https://docs.python.org/3/library/readline.html. Licence: PSF License 2, examples 0BSD.
