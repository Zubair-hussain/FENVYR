# curses --- Terminal handling for character-cell displays: Window objects

**`window`**

   Window objects, as returned by `initscr` and `newwin` above, have
   the following methods and attributes:

### Adding and inserting text

**`window.addch(ch[, attr])`**

            window.addch(y, x, ch[, attr])

   Paint character *ch* at `(y, x)` with attributes *attr*, overwriting any
   character previously painted at that location.  By default, the character
   position and attributes are the current settings for the window object.

   *ch* may be a single character, optionally followed by combining
   characters, that together occupy one character cell.

   **Note:**

      Writing outside the window, subwindow, or pad raises a `curses.error`.
      Attempting to write to the lower-right corner of a window, subwindow,
      or pad will cause an exception to be raised after the character is printed.

   Changed in version 3.16
      A character may now be given as a string of a base character followed
      by combining characters, instead of only a single character, or as a
      `complexchar` cell.

**`window.addstr(str[, attr])`**

            window.addstr(y, x, str[, attr])

   Paint the character string *str* at `(y, x)` with attributes
   *attr*, overwriting anything previously on the display.

   *str* may also be a `complexstr`, in which case each cell carries its
   own attributes and color pair, so *attr* must not be given.  A
   `complexstr` obtained from `in_wchstr` is written back
   unchanged.

   **Note:**

      * Writing outside the window, subwindow, or pad raises `curses.error`.
        Attempting to write to the lower-right corner of a window, subwindow,
        or pad will cause an exception to be raised after the string is printed.

      * A bug in ncurses, the backend for this Python module, could cause
        segfaults when resizing windows.  This was fixed in ncurses-6.1-20190511.
        If you are stuck with an earlier ncurses, you can avoid triggering it by
        not calling `addstr` with a *str* that has embedded newlines;
        instead, call `addstr` separately for each line.

   Changed in version 3.16
      *str* may now also be a `complexstr`, as described above.

**`window.addnstr(str, n[, attr])`**

            window.addnstr(y, x, str, n[, attr])

   Paint at most *n* characters of the character string *str* at
   `(y, x)` with attributes
   *attr*, overwriting anything previously on the display.

   Changed in version 3.16
      *str* may now also be a `complexstr`; see `addstr`.

**`window.echochar(ch[, attr])`**

   Add character *ch* with attribute *attr*, and immediately  call `refresh`
   on the window.

   Changed in version 3.16
      Wide and combining characters, and `complexchar` cells, are now
      accepted.

**`window.insch(ch[, attr])`**

            window.insch(y, x, ch[, attr])

   Insert character *ch* with attributes *attr* before the character under the
   cursor, or at `(y, x)` if specified.  All characters to the right of the
   cursor are shifted one position right, with the rightmost character on the
   line being lost.
   The cursor position does not change (after moving to *y*, *x*, if specified).

   Changed in version 3.16
      Wide and combining characters, and `complexchar` cells, are now
      accepted.

**`window.insstr(str[, attr])`**

            window.insstr(y, x, str[, attr])

   Insert a character string (as many characters as will fit on the line) before
   the character under the cursor.  All characters to the right of the cursor are
   shifted right, with the rightmost characters on the line being lost.  The cursor
   position does not change (after moving to *y*, *x*, if specified).

   *str* may also be a `complexstr`, in which case each cell carries its
   own attributes and color pair, so *attr* must not be given.

   Changed in version 3.16
      *str* may now also be a `complexstr`, as described above.

**`window.insnstr(str, n[, attr])`**

            window.insnstr(y, x, str, n[, attr])

   Insert a character string (as many characters as will fit on the line) before
   the character under the cursor, up to *n* characters.   If *n* is negative,
   the entire string is inserted. All characters to the right of the
   cursor are shifted right, with the rightmost characters on the line being lost.
   The cursor position does not change (after moving to *y*, *x*, if specified).

   Changed in version 3.16
      *str* may now also be a `complexstr`; see `insstr`.

### Deleting and inserting lines

**`window.delch([y, x])`**

   Delete the character under the cursor, or at `(y, x)` if specified.  All
   characters to the right on the same line are shifted one position left.

**`window.deleteln()`**

   Delete the line under the cursor. All following lines are moved up by one line.

**`window.insertln()`**

   Insert a blank line under the cursor. All following lines are moved down by one
   line.

**`window.insdelln(nlines)`**

   Insert *nlines* lines into the specified window above the current line.  The
   *nlines* bottom lines are lost.  For negative *nlines*, delete *nlines* lines
   starting with the one under the cursor, and move the remaining lines up.  The
   bottom *nlines* lines are cleared.  The current cursor position remains the
   same.

### Reading input

**`window.getch([y, x])`**

   Read a key press, after moving the cursor to *y*, *x* if specified,
   and return it as an integer.
   The window is refreshed first if it is not a pad and was modified since
   the last refresh.
   Wait until a key is pressed, or return `-1` if the read is non-blocking
   or times out (see `nodelay` and `timeout`).

   An ordinary key is returned as the code of a single byte of its encoding
   in the current locale,
   so a character encoded with several bytes takes several calls.
   For example, in a UTF-8 locale `'é'` is read as `195`, then `169`.
   Use `get_wch` to read it as a single character.

   In keypad mode (see `keypad`) function keys and other special keys
   are returned as one of the `KEY_* constants`,
   which cannot be mistaken for an ordinary key.
   Otherwise, or if their escape sequence does not arrive in time
   (see `notimeout` and `set_escdelay`),
   their bytes are returned one at a time.

   In echo mode (see `echo`) the key is added to the window as by
   `addch`; special keys are not echoed.

**`window.get_wch([y, x])`**

   Read a key press, after moving the cursor to *y*, *x* if specified,
   and return it as a one-character `str`.
   The window is refreshed first if it is not a pad and was modified since
   the last refresh.
   Wait until a key is pressed, or raise `error` if the read is
   non-blocking or times out (see `nodelay` and `timeout`).

   In keypad mode (see `keypad`) function keys and other special keys
   are returned as one of the `KEY_* constants`,
   an integer.
   Otherwise, or if their escape sequence does not arrive in time
   (see `notimeout` and `set_escdelay`),
   their characters are returned one at a time.

   In echo mode (see `echo`) the key is added to the window as by
   `addch`; special keys are not echoed.

   New in version 3.3

   Changed in version 3.16
      Also available on a narrow build, where only a character representable as a
      single byte (an 8-bit locale) can be returned.

**`window.getkey([y, x])`**

   Read a key press as `getch` does, but return it as a `str`:
   an ordinary key as a one-character string, the byte decoded as Latin-1,
   and a special key as its name, such as `'KEY_UP'` (see `keyname`).
   Raise `error` instead of returning `-1` if there is no input.

**`window.getstr()`**

            window.getstr(n)
            window.getstr(y, x)
            window.getstr(y, x, n)

   Read a line of input from the user, with primitive line editing capacity,
   after moving the cursor to *y*, *x* if specified.
   Return it as a bytes object, in the encoding of the current locale
   and without the terminating newline.
   At most *n* bytes are read;
   *n* defaults to and cannot exceed 2047.

   Use `get_wstr` to read the input as a `str`.

   Changed in version 3.14
      The maximum value for *n* was increased from 1023 to 2047.

**`window.get_wstr()`**

            window.get_wstr(n)
            window.get_wstr(y, x)
            window.get_wstr(y, x, n)

   Read a line of input from the user, with primitive line editing capacity,
   after moving the cursor to *y*, *x* if specified.
   Return it as a `str`, without the terminating newline.
   At most *n* characters are read;
   *n* defaults to and cannot exceed 2047.

   This is the wide-character variant of `getstr`.

   New in version 3.16

**`window.getdelay()`**

   Return the window's read timeout in milliseconds,
   as set by `nodelay` or `timeout`:
   `-1` for blocking, `0` for non-blocking,
   or a positive number of milliseconds.

   New in version 3.16

### Reading window contents

**`window.inch([y, x])`**

   Return the character at the given position in the window.
   The bottom 8 bits are the character proper and the upper bits are the attributes;
   extract them with the `A_CHARTEXT` and `A_ATTRIBUTES` bit-masks,
   and the color pair with `pair_number`.
   The character byte is the locale-encoded byte of the cell's character,
   consistent with `instr`.
   It cannot represent a cell holding combining characters, a character that does
   not fit in a single byte, or a color pair outside the `color_pair`
   range; use `in_wch` for those, which returns it as a `complexchar`.

**`window.in_wch([y, x])`**

   Return the complex character at the given position in the window as a
   `complexchar`.  Unlike `inch`, the returned object carries the
   cell's text (a spacing character optionally followed by combining characters)
   together with its attributes and color pair.

   New in version 3.16

**`window.instr([n])`**

            window.instr(y, x[, n])

   Read the text of the window from the current cursor position,
   or from *y*, *x* if specified, to the end of the line
   or at most *n* bytes if *n* is specified,
   and return it as a bytes object, in the encoding of the current locale.
   Attributes and color pairs are stripped;
   use `in_wchstr` to read them too.
   A character not representable in the encoding cannot be returned;
   use `in_wstr` for those.

   Changed in version 3.14
      The maximum value for *n* was increased from 1023 to 2047.

   Changed in version 3.16
      *n* is no longer limited to 2047.

**`window.in_wstr([n])`**

            window.in_wstr(y, x[, n])

   Read the text of the window from the current cursor position,
   or from *y*, *x* if specified, to the end of the line
   or at most *n* characters if *n* is specified,
   and return it as a `str`.
   Attributes and color pairs are stripped;
   use `in_wchstr` to read them too.

   This is the wide-character variant of `instr`.

   New in version 3.16

**`window.in_wchstr([n])`**

            window.in_wchstr(y, x[, n])

   Read the styled cells of the window from the current cursor position,
   or from *y*, *x* if specified, to the end of the line
   or at most *n* cells if *n* is specified,
   and return them as a `complexstr`.
   Unlike `instr` and `in_wstr`, each cell keeps its attributes
   and color pair, so the result can be written back unchanged
   with `addstr`.

   New in version 3.16

### Attributes

**`window.attroff(attr)`**

   Remove attribute *attr* from the "background" set applied to all writes to the
   current window.

**`window.attron(attr)`**

   Add attribute *attr* to the "background" set applied to all writes to the
   current window.

**`window.attrset(attr)`**

   Set the "background" set of attributes to *attr*.  This set is initially
   `0` (no attributes).

**`window.attr_get()`**

   Return the window's current rendition as a `(attrs, pair)` tuple,
   where *attrs* is the set of attributes and *pair* is the color pair number.

   Unlike `attron` and friends, which take packed `A_*` attributes,
   this method and the other `attr_*` methods work with the
   `WA_* attributes` and keep the color pair as a
   separate number, which lets them use color pairs that do not fit alongside
   the attributes in a single value.

   New in version 3.16

**`window.attr_set(attr, pair=0)`**

   Set the window's rendition to the attributes *attr* and the color pair *pair*.

   New in version 3.16

**`window.attr_on(attr)`**

   Turn on the attributes *attr* without affecting any others.

   New in version 3.16

**`window.attr_off(attr)`**

   Turn off the attributes *attr* without affecting any others.

   New in version 3.16

**`window.color_set(pair)`**

   Set the window's color pair to *pair*, leaving the other attributes unchanged.

   New in version 3.16

**`window.getattrs()`**

   Return the window's current attributes.

   New in version 3.16

**`window.standout()`**

   Turn on attribute *A_STANDOUT*.

**`window.standend()`**

   Turn off the standout attribute.  On some terminals this has the side effect of
   turning off all attributes.

**`window.chgat(attr)`**

            window.chgat(num, attr)
            window.chgat(y, x, attr)
            window.chgat(y, x, num, attr)

   Set the attributes of *num* characters at the current cursor position, or at
   position `(y, x)` if supplied. If *num* is not given or is `-1`,
   the attribute will be set on all the characters to the end of the line.  This
   function moves cursor to position `(y, x)` if supplied. The changed line
   will be touched using the `touchline` method so that the contents will
   be redisplayed by the next window refresh.

### Background

**`window.bkgd(ch[, attr])`**

   Set the background property of the window to the character *ch*, with
   attributes *attr*.  The change is then applied to every character position in
   that window:

   * The attribute of every character in the window  is changed to the new
     background attribute.

   * Wherever  the  former background character appears, it is changed to the new
     background character.

   Changed in version 3.16
      Wide and combining characters, and `complexchar` cells, are now
      accepted.

**`window.bkgdset(ch[, attr])`**

   Set the window's background.  A window's background consists of a character and
   any combination of attributes.  The attribute part of the background is combined
   (OR'ed) with all non-blank characters that are written into the window.  Both
   the character and attribute parts of the background are combined with the blank
   characters.  The background becomes a property of the character and moves with
   the character through any scrolling and insert/delete line/character operations.

   Changed in version 3.16
      Wide and combining characters, and `complexchar` cells, are now
      accepted.

**`window.getbkgd()`**

   Return the given window's current background character/attribute pair.
   Its components can be extracted like those of `inch`.
   It cannot represent a background set with a wide character or with a color
   pair outside the `color_pair` range; use `getbkgrnd` for those.

**`window.getbkgrnd()`**

   Return the given window's current background as a `complexchar`.
   Unlike `getbkgd`, the returned object carries the background character
   together with its attributes and color pair, and the color pair is not limited
   to the value that fits in a `color_pair`.

   New in version 3.16

### Clearing and erasing

**`window.erase()`**

   Clear the window.

**`window.clear()`**

   Like `erase`, but also cause the whole window to be repainted upon next
   call to `refresh`.

**`window.clrtobot()`**

   Erase from cursor to the end of the window: all lines below the cursor are
   deleted, and then the equivalent of `clrtoeol` is performed.

**`window.clrtoeol()`**

   Erase from cursor to the end of the line.

### Borders and lines

**`window.border([ls[, rs[, ts[, bs[, tl[, tr[, bl[, br]]]]]]]])`**

   Draw a border around the edges of the window. Each parameter specifies  the
   character to use for a specific part of the border; see the table below for more
   details.

   **Note:**

      A `0` value for any parameter will cause the default character to be used for
      that parameter.  Keyword parameters can *not* be used.  The defaults are listed
      in this table:

   +-----------+---------------------+-----------------------+------------------------+
   | Parameter | Description         | Default value         | Wide default value     |
   +===========+=====================+=======================+========================+
   | *ls*      | Left side           | `ACS_VLINE`    | `WACS_VLINE`    |
   +-----------+---------------------+-----------------------+------------------------+
   | *rs*      | Right side          | `ACS_VLINE`    | `WACS_VLINE`    |
   +-----------+---------------------+-----------------------+------------------------+
   | *ts*      | Top                 | `ACS_HLINE`    | `WACS_HLINE`    |
   +-----------+---------------------+-----------------------+------------------------+
   | *bs*      | Bottom              | `ACS_HLINE`    | `WACS_HLINE`    |
   +-----------+---------------------+-----------------------+------------------------+
   | *tl*      | Upper-left corner   | `ACS_ULCORNER` | `WACS_ULCORNER` |
   +-----------+---------------------+-----------------------+------------------------+
   | *tr*      | Upper-right corner  | `ACS_URCORNER` | `WACS_URCORNER` |
   +-----------+---------------------+-----------------------+------------------------+
   | *bl*      | Bottom-left corner  | `ACS_LLCORNER` | `WACS_LLCORNER` |
   +-----------+---------------------+-----------------------+------------------------+
   | *br*      | Bottom-right corner | `ACS_LRCORNER` | `WACS_LRCORNER` |
   +-----------+---------------------+-----------------------+------------------------+

   The wide default value is used when the border is drawn from string
   characters or `complexchar` cells.

   If any parameter is a byte character or an integer other than `0`, the
   border is drawn from byte characters, and every string character must be
   encodable as a single byte.

   Changed in version 3.16
      Wide and combining characters, and `complexchar` cells, are now
      accepted.  A single call cannot mix
      `complexchar` cells with integer or byte characters.

**`window.box([vertch, horch])`**

   Similar to `border`, but both *ls* and *rs* are *vertch* and both *ts* and
   *bs* are *horch*.  The default corner characters are always used by this function.

   Changed in version 3.16
      Wide and combining characters, and `complexchar` cells, are now
      accepted.  A single call cannot mix
      `complexchar` cells with integer or byte characters.

**`window.hline(ch, n[, attr])`**

            window.hline(y, x, ch, n[, attr])

   Display a horizontal line starting at `(y, x)` with length *n* consisting of
   the character *ch* with attributes *attr*.  The line stops at the right edge
   of the window if fewer than *n* cells are available.

   Changed in version 3.16
      Wide and combining characters, and `complexchar` cells, are now
      accepted.

**`window.vline(ch, n[, attr])`**

            window.vline(y, x, ch, n[, attr])

   Display a vertical line starting at `(y, x)` with length *n* consisting of the
   character *ch* with attributes *attr*.

   Changed in version 3.16
      Wide and combining characters, and `complexchar` cells, are now
      accepted.

### Cursor position and window geometry

**`window.move(new_y, new_x)`**

   Move cursor to `(new_y, new_x)`.

**`window.getyx()`**

   Return a tuple `(y, x)` of current cursor position  relative to the window's
   upper-left corner.

**`window.getbegyx()`**

   Return a tuple `(y, x)` of coordinates of upper-left corner.

**`window.getmaxyx()`**

   Return a tuple `(y, x)` of the height and width of the window.

**`window.getparyx()`**

   Return the beginning coordinates of this window relative to its parent window
   as a tuple `(y, x)`.  Return `(-1, -1)` if this window has no
   parent.

**`window.getparent()`**

   Return the parent window of this subwindow,
   or `None` if this window is not a subwindow.

   New in version 3.16

### Creating and resizing windows

**`window.subwin(begin_y, begin_x)`**

            window.subwin(nlines, ncols, begin_y, begin_x)

   Return a sub-window, whose upper-left corner is at the screen-relative
   coordinates `(begin_y, begin_x)`, and whose width/height is *ncols*/*nlines*.

   By default, the sub-window will extend from the specified position to the lower
   right corner of the window.

**`window.derwin(begin_y, begin_x)`**

            window.derwin(nlines, ncols, begin_y, begin_x)

   An abbreviation for "derive window", `derwin` is the same as calling
   `subwin`, except that *begin_y* and *begin_x* are relative to the origin
   of the window, rather than relative to the entire screen.  Return a window
   object for the derived window.

**`window.subpad(begin_y, begin_x)`**

            window.subpad(nlines, ncols, begin_y, begin_x)

   Return a sub-pad, whose upper-left corner is at `(begin_y, begin_x)`, and
   whose width/height is *ncols*/*nlines*.  The coordinates are relative to the
   parent pad (unlike `subwin`, which uses screen coordinates).  This
   method is only available for pads created with `newpad`.

**`window.dupwin()`**

   Return a new window that is an exact duplicate of the window: it has the same
   size, position, contents and attributes.  Unlike a window created by
   `subwin` or `derwin`, the duplicate is independent of the
   original -- it has its own cell buffer, so later changes to one do not affect
   the other.

   New in version 3.16

**`window.mvwin(new_y, new_x)`**

   Move the window so its upper-left corner is at `(new_y, new_x)`.

   Moving the window so that any part of it would be off the screen is an error:
   the window is not moved and `curses.error` is raised.

**`window.mvderwin(y, x)`**

   Move the window inside its parent window.  The screen-relative parameters of
   the window are not changed.  This routine is used to display different parts of
   the parent window at the same physical position on the screen.

**`window.resize(nlines, ncols)`**

   Reallocate storage for a curses window to adjust its dimensions to the
   specified values.  If either dimension is larger than the current values, the
   window's data is filled with blanks that have the current background
   rendition (as set by `bkgdset`) merged into them.

### Refreshing and redrawing

**`window.refresh([pminrow, pmincol, sminrow, smincol, smaxrow, smaxcol])`**

   Update the display immediately (sync actual screen with previous
   drawing/deleting methods).

   The 6 arguments can only be specified, and are then required, when the window
   is a pad created with `newpad`.  The additional parameters are needed to indicate what part
   of the pad and screen are involved. *pminrow* and *pmincol* specify the
   upper-left corner of the rectangle to be displayed in the pad.  *sminrow*,
   *smincol*, *smaxrow*, and *smaxcol* specify the edges of the rectangle to be
   displayed on the screen.  The lower-right corner of the rectangle to be
   displayed in the pad is calculated from the screen coordinates, since the
   rectangles must be the same size.  Both rectangles must be entirely contained
   within their respective structures.  Negative values of *pminrow*, *pmincol*,
   *sminrow*, or *smincol* are treated as if they were zero.

**`window.noutrefresh()`**

            window.noutrefresh(pminrow, pmincol, sminrow, smincol, smaxrow, smaxcol)

   Mark for refresh but wait.  This function updates the data structure
   representing the desired state of the window, but does not force an update of
   the physical screen.  To accomplish that, call  `doupdate`.

   The 6 arguments can only be specified, and are then required, when the window
   is a pad created with `newpad`; they have the same meaning as for
   `refresh`.

**`window.redrawln(beg, num)`**

   Indicate that the *num* screen lines, starting at line *beg*, are corrupted and
   should be completely redrawn on the next `refresh` call.

**`window.redrawwin()`**

   Touch the entire window, causing it to be completely redrawn on the next
   `refresh` call.

### Output options

**`window.clearok(flag)`**

   If *flag* is `True`, the next call to `refresh` will clear the window
   completely.

**`window.idlok(flag)`**

   If *flag* is `True`, `curses` will try to use hardware line
   editing facilities.  Otherwise, curses will not use them.

**`window.idcok(flag)`**

   If *flag* is `False`, curses no longer considers using the hardware insert/delete
   character feature of the terminal; if *flag* is `True`, use of character insertion
   and deletion is enabled.  When curses is first initialized, use of character
   insert/delete is enabled by default.

**`window.immedok(flag)`**

   If *flag* is `True`, any change in the window image automatically causes the
   window to be refreshed; you no longer have to call `refresh` yourself.
   However, it may degrade performance considerably, due to repeated calls to
   wrefresh.  This option is disabled by default.

**`window.leaveok(flag)`**

   If *flag* is `True`, cursor is left where it is on update, instead of being at "cursor
   position."  This reduces cursor movement where possible.

   If *flag* is `False`, cursor will always be at "cursor position" after an update.

**`window.scrollok(flag)`**

   Control what happens when the cursor of a window is moved off the edge of the
   window or scrolling region, either as a result of a newline action on the bottom
   line, or typing the last character of the last line.  If *flag* is `False`, the
   cursor is left on the bottom line.  If *flag* is `True`, the window is scrolled up
   one line.  Note that in order to get the physical scrolling effect on the
   terminal, it is also necessary to call `idlok`.

**`window.scroll([lines=1])`**

   Scroll the screen or scrolling region.  Scroll upward by *lines* lines if
   *lines* is positive, or downward if it is negative.
   Raise `curses.error` unless scrolling has been enabled for the window
   with `scrollok`.

**`window.setscrreg(top, bottom)`**

   Set the scrolling region from line *top* to line *bottom*. All scrolling actions
   will take place in this region.

**`window.getscrreg()`**

   Return a tuple `(top, bottom)` of the window's current scrolling region,
   as set by `setscrreg`.

   New in version 3.16

**`window.syncok(flag)`**

   If *flag* is `True`, then `syncup` is called automatically
   whenever there is a change in the window.

### Input options

**`window.keypad(flag)`**

   If *flag* is `True`, escape sequences generated by some keys (keypad,  function keys)
   will be interpreted by `curses`. If *flag* is `False`, escape sequences will be
   left as is in the input stream.
   Keypad mode is disabled by default, but `wrapper` enables it for the
   main window.

**`window.nodelay(flag)`**

   If *flag* is `True`, `getch` will be non-blocking.

**`window.notimeout(flag)`**

   If *flag* is `True`, escape sequences will not be timed out.

   If *flag* is `False`, after a few milliseconds, an escape sequence will not be
   interpreted, and will be left in the input stream as is.

**`window.timeout(delay)`**

   Set blocking or non-blocking read behavior for the window.  If *delay* is
   negative, blocking read is used (which will wait indefinitely for input).  If
   *delay* is zero, then non-blocking read is used, and `getch` will
   return `-1` if no input is waiting.  If *delay* is positive, then
   `getch` will block for *delay* milliseconds, and return `-1` if there is
   still no input at the end of that time.

### Overlapping and touch

**`window.overlay(destwin[, sminrow, smincol, dminrow, dmincol, dmaxrow, dmaxcol])`**

   Overlay the window on top of *destwin*. The windows need not be the same size,
   only the overlapping region is copied. This copy is non-destructive, which means
   that the current background character does not overwrite the old contents of
   *destwin*.

   To get fine-grained control over the copied region, the second form of
   `overlay` can be used. *sminrow* and *smincol* are the upper-left
   coordinates of the source window, and the other variables mark a rectangle in
   the destination window.

**`window.overwrite(destwin[, sminrow, smincol, dminrow, dmincol, dmaxrow, dmaxcol])`**

   Overwrite the window on top of *destwin*. The windows need not be the same size,
   in which case only the overlapping region is copied. This copy is destructive,
   which means that the current background character overwrites the old contents of
   *destwin*.

   To get fine-grained control over the copied region, the second form of
   `overwrite` can be used. *sminrow* and *smincol* are the upper-left
   coordinates of the source window, the other variables mark a rectangle in the
   destination window.

**`window.touchline(start, count[, changed])`**

   Pretend *count* lines have been changed, starting with line *start*.  If
   *changed* is supplied, it specifies whether the affected lines are marked as
   having been changed (*changed*\ `=True`) or unchanged (*changed*\ `=False`).

**`window.touchwin()`**

   Pretend the whole window has been changed, for purposes of drawing
   optimizations.

**`window.untouchwin()`**

   Mark all lines in  the  window  as unchanged since the last call to
   `refresh`.

**`window.syncup()`**

   Touch all locations in ancestors of the window that have been changed in  the
   window.

**`window.syncdown()`**

   Touch each location in the window that has been touched in any of its ancestor
   windows.  This routine is called by `refresh`, so it should almost never
   be necessary to call it manually.

**`window.cursyncup()`**

   Update the current cursor position of all the ancestors of the window to
   reflect the current cursor position of the window.

### Coordinate conversion

**`window.enclose(y, x)`**

   Test whether the given pair of screen-relative character-cell coordinates are
   enclosed by the given window, returning `True` or `False`.  It is useful for
   determining what subset of the screen windows enclose the location of a mouse
   event.

   Changed in version 3.10
      Previously it returned `1` or `0` instead of `True` or `False`.

**`window.mouse_trafo(y, x, to_screen)`**

   Convert between window-relative and screen-relative (`stdscr`-relative) character-cell coordinates.
   If *to_screen* is true, convert the window-relative coordinates *y*, *x* to screen-relative coordinates;
   otherwise convert in the opposite direction.
   The two coordinate systems differ when lines are reserved on the screen, for example for soft labels.

   Return the converted coordinates as a `(y, x)` tuple, or `None` if they lie outside the window.

   New in version 3.16

### Other

**`window.encoding`**

   Encoding used to encode the string arguments of the methods and to decode
   their results on a build without wide-character support.
   The encoding attribute is inherited from the parent window when a subwindow
   is created, for example with `window.subwin`.
   By default, current locale encoding is used (see `locale.getencoding`).

   New in version 3.3

**`window.putwin(file)`**

   Write all data associated with the window into the provided file object.  This
   information can be later retrieved using the `getwin` function.

**`window.use(func, /, *args, **kwargs)`**

   Call `func(window, *args, **kwargs)` with the lock of the window held,
   and return its result.
   This provides automatic protection for the window
   against concurrent access from another thread.

   Availability: if the underlying curses library provides `use_window()`.

   New in version 3.16

### State queries

**`window.is_cleared()`**

   Return the current value set by `clearok`.

   New in version 3.16

**`window.is_idcok()`**

   Return the current value set by `idcok`.

   New in version 3.16

**`window.is_idlok()`**

   Return the current value set by `idlok`.

   New in version 3.16

**`window.is_immedok()`**

   Return the current value set by `immedok`.

   New in version 3.16

**`window.is_keypad()`**

   Return the current value set by `keypad`.

   New in version 3.16

**`window.is_leaveok()`**

   Return the current value set by `leaveok`.

   New in version 3.16

**`window.is_linetouched(line)`**

   Return `True` if the specified line was modified since the last call to
   `refresh`; otherwise return `False`.  Raise a `curses.error`
   exception if *line* is not valid for the given window.

**`window.is_nodelay()`**

   Return the current value set by `nodelay`.

   New in version 3.16

**`window.is_notimeout()`**

   Return the current value set by `notimeout`.

   New in version 3.16

**`window.is_pad()`**

   Return `True` if the window is a pad created by `newpad`.

   New in version 3.16

**`window.is_scrollok()`**

   Return the current value set by `scrollok`.

   New in version 3.16

**`window.is_subwin()`**

   Return `True` if the window is a subwindow created by `subwin`
   or `derwin`.

   New in version 3.16

**`window.is_syncok()`**

   Return the current value set by `syncok`.

   New in version 3.16

**`window.is_wintouched()`**

   Return `True` if the specified window was modified since the last call to
   `refresh`; otherwise return `False`.

---
Source: Python documentation, https://docs.python.org/3/library/curses.html. Licence: PSF License 2, examples 0BSD.
