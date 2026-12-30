# traceback --- Print or retrieve a stack traceback: Module-Level Functions

**`print_tb(tb, limit=None, file=None)`**

   Print up to *limit* stack trace entries from
   `traceback object` *tb* (starting
   from the caller's frame) if *limit* is positive.  Otherwise, print the last
   `abs(limit)` entries.  If *limit* is omitted or `None`, all entries are
   printed.  If *file* is omitted or `None`, the output goes to
   `sys.stderr`; otherwise it should be an open
   `file` or `file-like object` to
   receive the output.

   **Note:**

      The meaning of the *limit* parameter is different than the meaning
      of `sys.tracebacklimit`. A negative *limit* value corresponds to
      a positive value of `sys.tracebacklimit`, whereas the behaviour of
      a positive *limit* value cannot be achieved with
      `sys.tracebacklimit`.

   Changed in version 3.5
       Added negative *limit* support.

**`print_exception(exc, /[, value, tb], limit=None, \`**

                              file=None, chain=True)

   Print exception information and stack trace entries from
   `traceback object`
   *tb* to *file*. This differs from `print_tb` in the following
   ways:

   * if *tb* is not `None`, it prints a header ``Traceback (most recent
     call last):``

   * it prints the exception type and *value* after the stack trace

   * if *type(value)* is `SyntaxError` and *value* has the appropriate
     format, it prints the line where the syntax error occurred with a caret
     indicating the approximate position of the error.

   Since Python 3.10, instead of passing *value* and *tb*, an exception object
   can be passed as the first argument. If *value* and *tb* are provided, the
   first argument is ignored in order to provide backwards compatibility.

   The optional *limit* argument has the same meaning as for `print_tb`.
   If *chain* is true (the default), then chained exceptions (the
   `BaseException.__cause__` or `BaseException.__context__`
   attributes of the exception) will be
   printed as well, like the interpreter itself does when printing an unhandled
   exception.

   Changed in version 3.5
      The *etype* argument is ignored and inferred from the type of *value*.

   Changed in version 3.10
      The *etype* parameter has been renamed to *exc* and is now
      positional-only.

**`print_exc(limit=None, file=None, chain=True)`**

   This is a shorthand for ``print_exception(sys.exception(), limit=limit, file=file,
   chain=chain)``.

**`print_last(limit=None, file=None, chain=True)`**

   This is a shorthand for ``print_exception(sys.last_exc, limit=limit, file=file,
   chain=chain)``.  In general it will work only after an exception has reached
   an interactive prompt (see `sys.last_exc`).

**`print_stack(f=None, limit=None, file=None)`**

   Print up to *limit* stack trace entries (starting from the invocation
   point) if *limit* is positive.  Otherwise, print the last `abs(limit)`
   entries.  If *limit* is omitted or `None`, all entries are printed.
   The optional *f* argument can be used to specify an alternate
   `stack frame`
   to start.  The optional *file* argument has the same meaning as for
   `print_tb`.

   Changed in version 3.5
          Added negative *limit* support.

**`extract_tb(tb, limit=None)`**

   Return a `StackSummary` object representing a list of "pre-processed"
   stack trace entries extracted from the
   `traceback object` *tb*.  It is useful
   for alternate formatting of stack traces.  The optional *limit* argument has
   the same meaning as for `print_tb`.  A "pre-processed" stack trace
   entry is a `FrameSummary` object with attributes representing the
   information that is usually printed for a stack trace.

**`extract_stack(f=None, limit=None)`**

   Extract the raw traceback from the current
   `stack frame`.  The return value has
   the same format as for `extract_tb`.  The optional *f* and *limit*
   arguments have the same meaning as for `print_stack`.

**`print_list(extracted_list, file=None)`**

   Print a list of `FrameSummary` objects as returned by
   `extract_tb` or `extract_stack`, or a list of old-style tuples
   (see `StackSummary.from_list`), as a formatted stack trace to the
   given file.
   If *file* is `None`, the output is written to `sys.stderr`.

**`format_list(extracted_list)`**

   Given a list of `FrameSummary` objects as returned by
   `extract_tb` or `extract_stack`, or a list of old-style tuples
   (see `StackSummary.from_list`), return a list of strings ready for
   printing.  Each string in the resulting list corresponds to the item with
   the same index in the argument list.  Each string ends in a newline; the
   strings may contain internal newlines as well, for those items whose source
   text line is not `None`.

**`format_exception_only(exc, /[, value], *, show_group=False)`**

   Format the exception part of a traceback using an exception value such as
   given by `sys.last_exc`.  The return value is a list of strings, each
   ending in a newline.  The list contains the exception's message, which is
   normally a single string; however, for `SyntaxError` exceptions, it
   contains several lines that (when printed) display detailed information
   about where the syntax error occurred. Following the message, the list
   contains the exception's `notes`.

   Since Python 3.10, instead of passing *value*, an exception object
   can be passed as the first argument.  If *value* is provided, the first
   argument is ignored in order to provide backwards compatibility.

   When *show_group* is `True`, and the exception is an instance of
   `BaseExceptionGroup`, the nested exceptions are included as
   well, recursively, with indentation relative to their nesting depth.

   Changed in version 3.10
      The *etype* parameter has been renamed to *exc* and is now
      positional-only.

   Changed in version 3.11
      The returned list now includes any
      `notes` attached to the exception.

   Changed in version 3.13
      *show_group* parameter was added.

**`format_exception(exc, /[, value, tb], limit=None, chain=True)`**

   Format a stack trace and the exception information.  The arguments  have the
   same meaning as the corresponding arguments to `print_exception`.  The
   return value is a list of strings, each ending in a newline and some
   containing internal newlines.  When these lines are concatenated and printed,
   exactly the same text is printed as does `print_exception`.

   Changed in version 3.5
      The *etype* argument is ignored and inferred from the type of *value*.

   Changed in version 3.10
      This function's behavior and signature were modified to match
      `print_exception`.

**`format_exc(limit=None, chain=True)`**

   This is like `print_exc(limit)` but returns a string instead of printing to
   a file.

**`format_tb(tb, limit=None)`**

   A shorthand for `format_list(extract_tb(tb, limit))`.

**`format_stack(f=None, limit=None)`**

   A shorthand for `format_list(extract_stack(f, limit))`.

**`clear_frames(tb)`**

   Clears the local variables of all the stack frames in a
   `traceback` *tb*
   by calling the `frame.clear` method of each
   `frame object`.

   New in version 3.4

**`walk_stack(f)`**

   Walk a stack following `f.f_back` from the given frame,
   yielding the frame
   and line number for each frame. If *f* is `None`, the current stack is
   used. This helper is used with `StackSummary.extract`.

   New in version 3.5

   Changed in version 3.14
      This function previously returned a generator that would walk the stack
      when first iterated over. The generator returned now is the state of the
      stack when `walk_stack` is called.

**`walk_tb(tb)`**

   Walk a traceback following `traceback.tb_next` yielding the frame and
   line number
   for each frame. This helper is used with `StackSummary.extract`.

   New in version 3.5

---
Source: Python documentation, https://docs.python.org/3/library/traceback.html. Licence: PSF License 2, examples 0BSD.
