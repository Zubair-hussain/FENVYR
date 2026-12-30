# curses --- Terminal handling for character-cell displays: Textbox objects

You can instantiate a `Textbox` object as follows:

**`Textbox(win, insert_mode=False)`**

   Return a textbox widget object.  The *win* argument should be a curses
   `window` object in which the textbox is to
   be contained.  If *insert_mode* is true, the textbox inserts typed
   characters, shifting existing text to the right, rather than overwriting it.
   The edit cursor of the textbox is initially located at the
   upper-left corner of the containing window, with coordinates `(0, 0)`.
   The instance's `stripspaces` flag is initially on.

   Changed in version 3.16
      Entering and reading back the full Unicode range, including combining
      characters, is now supported when curses is built with wide-character
      support.

   `Textbox` objects have the following methods:

   **`edit(validate=None)`**

      This is the entry point you will normally use.  It accepts editing
      keystrokes until one of the termination keystrokes is entered.  If
      *validate* is supplied, it must be a function.  It will be called for
      each keystroke entered with the keystroke as a parameter; command dispatch
      is done on the result.  If it returns a false value, the keystroke is
      ignored.  This method returns the window contents as a
      string; whether blanks in the window are included is affected by the
      `stripspaces` attribute.

      Changed in version 3.16
         *validate* is now called with a non-ASCII character as a string;
         other keystrokes are still passed as an integer.

   **`do_command(ch)`**

      Process a single command keystroke.  Returns `1` to continue editing,
      or `0` if a termination keystroke was processed.  Here are the supported
      special keystrokes:

      +------------------+-------------------------------------------+
      | Keystroke        | Action                                    |
      +==================+===========================================+
      | `Control-A` | Go to left edge of window.                |
      +------------------+-------------------------------------------+
      | `Control-B` | Cursor left, wrapping to previous line if |
      |                  | appropriate.                              |
      +------------------+-------------------------------------------+
      | `Control-D` | Delete character under cursor.            |
      +------------------+-------------------------------------------+
      | `Control-E` | Go to right edge (stripspaces off) or end |
      |                  | of line (stripspaces on).                 |
      +------------------+-------------------------------------------+
      | `Control-F` | Cursor right, wrapping to next line when  |
      |                  | appropriate.                              |
      +------------------+-------------------------------------------+
      | `Control-G` | Terminate, returning the window contents. |
      +------------------+-------------------------------------------+
      | `Control-H` | Delete character backward.                |
      +------------------+-------------------------------------------+
      | `Control-J` | Terminate if the window is 1 line,        |
      |                  | otherwise move to the start of the next   |
      |                  | line.                                     |
      +------------------+-------------------------------------------+
      | `Control-K` | If line is blank, delete it, otherwise    |
      |                  | clear to end of line.                     |
      +------------------+-------------------------------------------+
      | `Control-L` | Refresh screen.                           |
      +------------------+-------------------------------------------+
      | `Control-N` | Cursor down; move down one line.          |
      +------------------+-------------------------------------------+
      | `Control-O` | Insert a blank line at cursor location.   |
      +------------------+-------------------------------------------+
      | `Control-P` | Cursor up; move up one line.              |
      +------------------+-------------------------------------------+

      Move operations do nothing if the cursor is at an edge where the movement
      is not possible.  The following synonyms are supported where possible:

      +--------------------------------+------------------+
      | Constant                       | Keystroke        |
      +================================+==================+
      | `curses.KEY_LEFT`      | `Control-B` |
      +--------------------------------+------------------+
      | `curses.KEY_RIGHT`     | `Control-F` |
      +--------------------------------+------------------+
      | `curses.KEY_UP`        | `Control-P` |
      +--------------------------------+------------------+
      | `curses.KEY_DOWN`      | `Control-N` |
      +--------------------------------+------------------+
      | `curses.KEY_BACKSPACE` | `Control-h` |
      +--------------------------------+------------------+

      All other keystrokes are treated as a command to insert the given
      character and move right (with line wrapping).

   **`gather()`**

      Return the window contents as a string; whether blanks in the
      window are included is affected by the `stripspaces` member.

   **`stripspaces`**

      This attribute is a flag which controls the interpretation of blanks in
      the window.  When it is on, trailing blanks on each line are ignored; any
      cursor motion that would land the cursor on a trailing blank goes to the
      end of that line instead, and trailing blanks are stripped when the window
      contents are gathered.

---
Source: Python documentation, https://docs.python.org/3/library/curses.html. Licence: PSF License 2, examples 0BSD.
