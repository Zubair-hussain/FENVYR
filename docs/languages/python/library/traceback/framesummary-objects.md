# traceback --- Print or retrieve a stack traceback: FrameSummary Objects

New in version 3.5

A `FrameSummary` object represents a single `frame`
in a `traceback`.

**`FrameSummary(filename, lineno, name, *,\`**

                        lookup_line=True, locals=None,\
                        line=None, end_lineno=None, colno=None, end_colno=None)

   Represents a single `frame` in the
   `traceback` or stack that is being formatted
   or printed. It may optionally have a stringified version of the frame's
   locals included in it. If *lookup_line* is `False`, the source code is not
   looked up until the `FrameSummary` has the `FrameSummary.line`
   attribute accessed (which also happens when casting it to a `tuple`).
   `FrameSummary.line` may be directly provided, and will prevent line
   lookups happening at all. *locals* is an optional local variable
   mapping, and if supplied the variable representations are stored in the
   summary for later display.

   `FrameSummary` instances have the following attributes:

   **`FrameSummary.filename`**

      The filename of the source code for this frame. Equivalent to accessing
      `f.f_code.co_filename` on a
      `frame object` *f*.

   **`FrameSummary.lineno`**

      The line number of the source code for this frame.

   **`FrameSummary.name`**

      Equivalent to accessing `f.f_code.co_name` on
      a `frame object` *f*.

   **`FrameSummary.line`**

      The source line at `FrameSummary.lineno`,
      with leading and trailing whitespace stripped.
      If the source is not available, it is `None`.

   **`FrameSummary.end_lineno`**

      The last line number of the source code for this frame.
      By default, it is set to `lineno` and indexation starts from 1.

      Changed in version 3.13
         The default value changed from `None` to `lineno`.

   **`FrameSummary.colno`**

      The column number of the source code for this frame.
      By default, it is `None` and indexation starts from 0.

   **`FrameSummary.end_colno`**

      The last column number of the source code for this frame.
      By default, it is `None` and indexation starts from 0.

---
Source: Python documentation, https://docs.python.org/3/library/traceback.html. Licence: PSF License 2, examples 0BSD.
