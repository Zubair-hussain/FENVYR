# curses --- Terminal handling for character-cell displays

**`curses`**

              terminal handling.

**Source code:** `Lib/curses`

--------------

The `curses` module provides an interface to the curses library, the
de-facto standard for portable advanced terminal handling.

While curses is most widely used in the Unix environment, versions are available
for Windows, DOS, and possibly other systems as well.  This extension module is
designed to match the API of ncurses, an open-source curses library hosted on
Linux and the BSD variants of Unix.

**Note:**

   Whenever the documentation mentions a *character* it can be specified
   as an integer, a one-character Unicode string or a one-byte byte string.
   An integer is the code of a single encoded byte, optionally combined with
   attributes and a color pair, as returned by `window.inch`.
   Methods that write to a window accept also a character cell: a Unicode
   string of a spacing character followed by combining characters, or a
   `complexchar`.

   Whenever the documentation mentions a *character string* it can be specified
   as a Unicode string or a byte string.
   Methods that write to a window accept also a `complexstr`.

**Note:**

   Whether curses may be used from several threads
   depends on the underlying library and how it was built.
   In many implementations, including the default build of ncurses,
   the screen state is shared and not thread-safe;
   since the blocking and refresh methods
   (such as `window.getch` and `window.refresh`)
   release the `GIL`,
   unsynchronized use from several threads can then crash the interpreter.
   Serialize the calls,
   or wrap them in `window.use` and `screen.use`.

**See also:**

   Module `curses.ascii`
      Utilities for working with ASCII characters, regardless of your locale settings.

   Module `curses.panel`
      A panel stack extension that adds depth to  curses windows.

   Module `curses.textpad`
      Editable text widget for curses supporting  `Emacs`\ -like bindings.

   `curses-howto`
      Tutorial material on using curses with Python, by Andrew Kuchling and Eric
      Raymond.

---
Source: Python documentation, https://docs.python.org/3/library/curses.html. Licence: PSF License 2, examples 0BSD.
