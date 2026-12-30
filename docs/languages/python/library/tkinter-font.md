# tkinter.font --- Tkinter font wrapper

**`tkinter.font`**

**Source code:** `Lib/tkinter/font.py`

--------------

The `tkinter.font` module provides the `Font` class for creating
and using named fonts.

The different font weights and slants are:

**`NORMAL`**

          BOLD
          ITALIC
          ROMAN

**`Font(root=None, font=None, name=None, exists=False, **options)`**

   The `Font` class represents a font used by Tk widgets.
   It either creates a new *named font* or refers to an existing font.
   A named font is Tk's way of identifying a font as a single object that can
   be referred to by name and reconfigured in place,
   rather than respecifying its attributes at each use.

   With *exists* false (the default), a new named font is created.
   Its attributes are taken from the font description *font* if it is given,
   overridden by any keyword *options*.
   The new font is named *name*, or a generated unique name if *name* is
   omitted.

   With *exists* true, an existing font is referred to instead of being
   created.
   If *name* is given, it is the name of the font,
   which is reconfigured by *font* and *options* if either is given.
   If *name* is omitted, the font description *font* is wrapped as is,
   without creating a named font,
   so that it is used without loss of precision by `actual`,
   `measure` and `metrics`.
   In this case no keyword options are accepted,
   and the `name` attribute is the description itself rather than a
   string.

   The font description *font* is a tuple of the family name, the size and
   zero or more styles,
   or any other form accepted by Tk, such as the name of a named font.

   The keyword *options* are:

      | *family* - font family, for example, Courier, Times
      | *size* - font size
      |     If *size* is positive it is interpreted as size in points.
      |     If *size* is a negative number its absolute value is treated
      |     as size in pixels.
      | *weight* - font emphasis (NORMAL, BOLD)
      | *slant* - ROMAN, ITALIC
      | *underline* - font underlining (0 - none, 1 - underline)
      | *overstrike* - font strikeout (0 - none, 1 - strikeout)

   Changed in version 3.10
      Two fonts now compare equal (`==`) only when both are `Font`
      instances with the same name belonging to the same Tcl interpreter.

   Changed in version 3.16
      A font description can now be wrapped without creating a new named font,
      and keyword options now override the attributes of the specified *font*.

   **`actual(option=None, displayof=None)`**

      Return the actual attributes of the font, which may differ from the
      requested ones because of platform limitations.
      With no *option*, return a dictionary of all the attributes; if *option*
      is given, return the value of that single attribute.
      The attributes are resolved on the display of the *displayof* widget,
      or the main application window if it is not specified.

   **`cget(option)`**

      Retrieve an attribute of the font.

      **Note:**

         `cget` and `configure` operate on a named font and raise
         `tkinter.TclError` for a wrapped font description.
         Use `actual` to query the attributes of the latter.

   **`config(**options)`**

   **`configure(**options)`**

      Modify one or more attributes of the font.
      With no arguments, return a dictionary of the current attributes.

      `config` is an alias of `configure`.

   **`copy()`**

      Return a distinct copy of the current font:
      a new named font with the same attributes but a different name,
      which can be reconfigured independently of the original.
      If the current font wraps a font description,
      the copy is instead a named font with its resolved attributes.

   **`measure(text, displayof=None)`**

      Return amount of space the text would occupy on the specified display
      when formatted in the current font, as an integer number of pixels.
      If no display is specified then the main application window is assumed.

   **`metrics(*options, **kw)`**

      Return font-specific data.
      With no options, return a dictionary mapping each metric name to its
      integer value; if one option name is given, return that metric's value as
      an integer.
      Options include:

      *ascent* - distance between baseline and highest point that a
      character of the font can occupy

      *descent* - distance between baseline and lowest point that a
      character of the font can occupy

      *linespace* - minimum vertical separation necessary between any two
      characters of the font that ensures no vertical overlap between lines.

      *fixed* - 1 if font is fixed-width else 0

**`families(root=None, displayof=None)`**

   Return a tuple of the names of the available font families.

**`names(root=None)`**

   Return a tuple of the names of all the defined fonts.

**`nametofont(name, root=None)`**

   Return a `Font` representation of the existing named font *name*.
   *root* is the widget whose Tcl interpreter owns the font; if omitted, the
   default root window is used.

   Changed in version 3.10
      The *root* parameter was added.

---
Source: Python documentation, https://docs.python.org/3/library/tkinter.font.html. Licence: PSF License 2, examples 0BSD.
