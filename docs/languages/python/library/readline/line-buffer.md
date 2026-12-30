# readline --- GNU readline interface: Line buffer

The following functions operate on the line buffer:

**`get_line_buffer()`**

   Return the current contents of the line buffer (`rl_line_buffer`
   in the underlying library).

**`insert_text(string)`**

   Insert text into the line buffer at the cursor position.  This calls
   `rl_insert_text` in the underlying library, but ignores
   the return value.

**`redisplay()`**

   Change what's displayed on the screen to reflect the current contents of the
   line buffer.  This calls `rl_redisplay` in the underlying library.

---
Source: Python documentation, https://docs.python.org/3/library/readline.html. Licence: PSF License 2, examples 0BSD.
