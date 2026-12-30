# traceback --- Print or retrieve a stack traceback: StackSummary Objects

New in version 3.5

`StackSummary` objects represent a call stack ready for formatting.

**`StackSummary`**

   **`extract(frame_gen, *, limit=None, lookup_lines=True, capture_locals=False)`**

      Construct a `StackSummary` object from a frame generator (such as
      is returned by `traceback.walk_stack` or
      `traceback.walk_tb`).

      If *limit* is supplied, only this many frames are taken from *frame_gen*.
      If *lookup_lines* is `False`, the returned `FrameSummary`
      objects will not have read their lines in yet, making the cost of
      creating the `StackSummary` cheaper (which may be valuable if it
      may not actually get formatted). If *capture_locals* is `True` the
      local variables in each `FrameSummary` are captured as object
      representations.

      Changed in version 3.12
         Exceptions raised from `repr` on a local variable (when
         *capture_locals* is `True`) are no longer propagated to the caller.

   **`from_list(a_list)`**

      Construct a `StackSummary` object from a supplied list of
      `FrameSummary` objects or old-style list of tuples.  Each tuple
      should be a 4-tuple with *filename*, *lineno*, *name*, *line* as the
      elements.

   **`format()`**

      Returns a list of strings ready for printing.  Each string in the
      resulting list corresponds to a single `frame` from
      the stack.
      Each string ends in a newline; the strings may contain internal
      newlines as well, for those items with source text lines.

      For long sequences of the same frame and line, the first few
      repetitions are shown, followed by a summary line stating the exact
      number of further repetitions.

      Changed in version 3.6
         Long sequences of repeated frames are now abbreviated.

   **`format_frame_summary(frame_summary)`**

      Returns a string for printing one of the `frames`
      involved in the stack.
      This method is called for each `FrameSummary` object to be
      printed by `StackSummary.format`. If it returns `None`, the
      frame is omitted from the output.

      New in version 3.11

---
Source: Python documentation, https://docs.python.org/3/library/traceback.html. Licence: PSF License 2, examples 0BSD.
