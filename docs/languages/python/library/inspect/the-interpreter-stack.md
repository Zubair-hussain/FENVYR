# inspect --- Inspect live objects: The interpreter stack

Some of the following functions return
`FrameInfo` objects. For backwards compatibility these objects allow
tuple-like operations on all attributes except `positions`. This behavior
is considered deprecated and may be removed in the future.

**`FrameInfo`**

   **`frame`**

      The `frame object` that the record corresponds to.

   **`filename`**

      The file name associated with the code being executed by the frame this record
      corresponds to.

   **`lineno`**

      The line number of the current line associated with the code being
      executed by the frame this record corresponds to.

   **`function`**

      The function name that is being executed by the frame this record corresponds to.

   **`code_context`**

      A list of lines of context from the source code that's being executed by the frame
      this record corresponds to.

   **`index`**

      The index of the current line being executed in the `code_context` list.

   **`positions`**

      A `dis.Positions` object containing the start line number, end line
      number, start column offset, and end column offset associated with the
      instruction being executed by the frame this record corresponds to.

   Changed in version 3.5
      Return a `named tuple` instead of a `tuple`.

   Changed in version 3.11
      `FrameInfo` is now a class instance
      (that is backwards compatible with the previous `named tuple`).

**`Traceback`**

   **`filename`**

      The file name associated with the code being executed by the frame this traceback
      corresponds to.

   **`lineno`**

      The line number of the current line associated with the code being
      executed by the frame this traceback corresponds to.

   **`function`**

      The function name that is being executed by the frame this traceback corresponds to.

   **`code_context`**

      A list of lines of context from the source code that's being executed by the frame
      this traceback corresponds to.

   **`index`**

      The index of the current line being executed in the `code_context` list.

   **`positions`**

      A `dis.Positions` object containing the start line number, end
      line number, start column offset, and end column offset associated with
      the instruction being executed by the frame this traceback corresponds
      to.

   Changed in version 3.11
      `Traceback` is now a class instance
      (that is backwards compatible with the previous `named tuple`).

**Note:**

   Keeping references to frame objects, as found in the first element of the frame
   records these functions return, can cause your program to create reference
   cycles.  Once a reference cycle has been created, the lifespan of all objects
   which can be accessed from the objects which form the cycle can become much
   longer even if Python's optional cycle detector is enabled.  If such cycles must
   be created, it is important to ensure they are explicitly broken to avoid the
   delayed destruction of objects and increased memory consumption which occurs.

   Though the cycle detector will catch these, destruction of the frames (and local
   variables) can be made deterministic by removing the cycle in a
   `finally` clause.  This is also important if the cycle detector was
   disabled when Python was compiled or using `gc.disable`.  For example:

```python
def handle_stackframe_without_leak():
    frame = inspect.currentframe()
    try:
        # do something with the frame
    finally:
        del frame
```

   If you want to keep the frame around (for example to print a traceback
   later), you can also break reference cycles by using the
   `frame.clear` method.

The optional *context* argument supported by most of these functions specifies
the number of lines of context to return, which are centered around the current
line.

**`getframeinfo(frame, context=1)`**

   Get information about a frame or traceback object.  A `Traceback` object
   is returned.

   Changed in version 3.11
      A `Traceback` object is returned instead of a named tuple.

**`getouterframes(frame, context=1)`**

   Get a list of `FrameInfo` objects for a frame and all outer frames.
   These frames represent the calls that lead to the creation of *frame*. The
   first entry in the returned list represents *frame*; the last entry
   represents the outermost call on *frame*'s stack.

   Changed in version 3.5
      A list of `named tuples`
      `FrameInfo(frame, filename, lineno, function, code_context, index)`
      is returned.

   Changed in version 3.11
      A list of `FrameInfo` objects is returned.

**`getinnerframes(traceback, context=1)`**

   Get a list of `FrameInfo` objects for a traceback's frame and all
   inner frames.  These frames represent calls made as a consequence of *frame*.
   The first entry in the list represents *traceback*; the last entry represents
   where the exception was raised.

   Changed in version 3.5
      A list of `named tuples`
      `FrameInfo(frame, filename, lineno, function, code_context, index)`
      is returned.

   Changed in version 3.11
      A list of `FrameInfo` objects is returned.

**`currentframe()`**

   Return the frame object for the caller's stack frame.

   **CPython detail:**

      This function relies on Python stack frame support in the interpreter,
      which isn't guaranteed to exist in all implementations of Python.  If
      running in an implementation without Python stack frame support this
      function returns `None`.

**`stack(context=1)`**

   Return a list of `FrameInfo` objects for the caller's stack.  The
   first entry in the returned list represents the caller; the last entry
   represents the outermost call on the stack.

   Changed in version 3.5
      A list of `named tuples`
      `FrameInfo(frame, filename, lineno, function, code_context, index)`
      is returned.

   Changed in version 3.11
      A list of `FrameInfo` objects is returned.

**`trace(context=1)`**

   Return a list of `FrameInfo` objects for the stack between the current
   frame and the frame in which an exception currently being handled was raised
   in.  The first entry in the list represents the caller; the last entry
   represents where the exception was raised.

   Changed in version 3.5
      A list of `named tuples`
      `FrameInfo(frame, filename, lineno, function, code_context, index)`
      is returned.

   Changed in version 3.11
      A list of `FrameInfo` objects is returned.

---
Source: Python documentation, https://docs.python.org/3/library/inspect.html. Licence: PSF License 2, examples 0BSD.
