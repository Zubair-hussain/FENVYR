# curses --- Terminal handling for character-cell displays: Constants

### General

The `curses` module defines the following data members:

**`ERR`**

   Some curses routines  that  return  an integer, such as `window.getch`, return
   `ERR` upon failure.

**`OK`**

   Some curses routines  that  return  an integer, such as  `napms`, return
   `OK` upon success.

**`version`**

   A bytes object representing the current version of the module.

**`ncurses_version`**

   A named tuple containing the three components of the ncurses library
   version: *major*, *minor*, and *patch*.  All values are integers.  The
   components can also be accessed by name,  so `curses.ncurses_version[0]`
   is equivalent to `curses.ncurses_version.major` and so on.

   Availability: if the ncurses library is used.

   New in version 3.8

**`COLORS`**

   The maximum number of colors the terminal can support.
   It is defined only after the call to `start_color`.

**`COLOR_PAIRS`**

   The maximum number of color pairs the terminal can support.
   It is defined only after the call to `start_color`.

**`COLS`**

   The width of the screen, that is, the number of columns.
   It is defined only after the call to `initscr`.
   Updated by `update_lines_cols`, `resizeterm` and
   `resize_term`.

**`LINES`**

   The height of the screen, that is, the number of lines.
   It is defined only after the call to `initscr`.
   Updated by `update_lines_cols`, `resizeterm` and
   `resize_term`.

### Attributes

Some constants are available to specify character cell attributes.
The exact constants available are system dependent.

+------------------------+-------------------------+------------------------------------------+
| Attribute              | Wide attribute          | Meaning                                  |
+========================+=========================+==========================================+
| .. data:: A_ALTCHARSET | .. data:: WA_ALTCHARSET | Alternate character set mode             |
+------------------------+-------------------------+------------------------------------------+
| .. data:: A_BLINK      | .. data:: WA_BLINK      | Blink mode                               |
+------------------------+-------------------------+------------------------------------------+
| .. data:: A_BOLD       | .. data:: WA_BOLD       | Bold mode                                |
+------------------------+-------------------------+------------------------------------------+
| .. data:: A_DIM        | .. data:: WA_DIM        | Dim mode                                 |
+------------------------+-------------------------+------------------------------------------+
| .. data:: A_INVIS      | .. data:: WA_INVIS      | Invisible or blank mode                  |
+------------------------+-------------------------+------------------------------------------+
| .. data:: A_ITALIC     | .. data:: WA_ITALIC     | Italic mode                              |
+------------------------+-------------------------+------------------------------------------+
| .. data:: A_NORMAL     | .. data:: WA_NORMAL     | Normal attribute                         |
+------------------------+-------------------------+------------------------------------------+
| .. data:: A_PROTECT    | .. data:: WA_PROTECT    | Protected mode                           |
+------------------------+-------------------------+------------------------------------------+
| .. data:: A_REVERSE    | .. data:: WA_REVERSE    | Reverse background and foreground colors |
+------------------------+-------------------------+------------------------------------------+
| .. data:: A_STANDOUT   | .. data:: WA_STANDOUT   | Standout mode                            |
+------------------------+-------------------------+------------------------------------------+
| .. data:: A_UNDERLINE  | .. data:: WA_UNDERLINE  | Underline mode                           |
+------------------------+-------------------------+------------------------------------------+
| .. data:: A_HORIZONTAL | .. data:: WA_HORIZONTAL | Horizontal highlight                     |
+------------------------+-------------------------+------------------------------------------+
| .. data:: A_LEFT       | .. data:: WA_LEFT       | Left highlight                           |
+------------------------+-------------------------+------------------------------------------+
| .. data:: A_LOW        | .. data:: WA_LOW        | Low highlight                            |
+------------------------+-------------------------+------------------------------------------+
| .. data:: A_RIGHT      | .. data:: WA_RIGHT      | Right highlight                          |
+------------------------+-------------------------+------------------------------------------+
| .. data:: A_TOP        | .. data:: WA_TOP        | Top highlight                            |
+------------------------+-------------------------+------------------------------------------+
| .. data:: A_VERTICAL   | .. data:: WA_VERTICAL   | Vertical highlight                       |
+------------------------+-------------------------+------------------------------------------+

New in version 3.7
   `A_ITALIC` was added.

The `window.attr_get`, `window.attr_set`, `window.attr_on`
and `window.attr_off` methods use the parallel set of `WA_*` constants
listed above.
Each has the same meaning as the corresponding `A_*` attribute
(`WA_BOLD` like `A_BOLD`, and so on), but belongs to the
`attr_t` type rather than being packed into a character.
In ncurses the two sets share the same values, but other curses implementations
may give them different ones, so use the `WA_*` constants with the `attr_*`
methods.

New in version 3.16
   The `WA_*` constants were added.

Several constants are available to extract corresponding attributes returned
by some methods.

+-------------------------+--------------------------+--------------------------------------------------+
| Bit-mask                | Wide bit-mask            | Meaning                                          |
+=========================+==========================+==================================================+
| .. data:: A_ATTRIBUTES  | .. data:: WA_ATTRIBUTES  | Bit-mask to extract attributes                   |
+-------------------------+--------------------------+--------------------------------------------------+
| .. data:: A_CHARTEXT    |                          | Bit-mask to extract a character                  |
+-------------------------+--------------------------+--------------------------------------------------+
| .. data:: A_COLOR       |                          | Bit-mask to extract color-pair field information |
+-------------------------+--------------------------+--------------------------------------------------+

### Keys

Keys are referred to by integer constants with names starting with  `KEY_`.
The exact keycaps available are system dependent.

+-------------------------+--------------------------------------------+
| Key constant            | Key                                        |
+=========================+============================================+
| .. data:: KEY_MIN       | Minimum key value                          |
+-------------------------+--------------------------------------------+
| .. data:: KEY_BREAK     | Break key (unreliable)                     |
+-------------------------+--------------------------------------------+
| .. data:: KEY_DOWN      | Down-arrow                                 |
+-------------------------+--------------------------------------------+
| .. data:: KEY_UP        | Up-arrow                                   |
+-------------------------+--------------------------------------------+
| .. data:: KEY_LEFT      | Left-arrow                                 |
+-------------------------+--------------------------------------------+
| .. data:: KEY_RIGHT     | Right-arrow                                |
+-------------------------+--------------------------------------------+
| .. data:: KEY_HOME      | Home key (upward+left arrow)               |
+-------------------------+--------------------------------------------+
| .. data:: KEY_BACKSPACE | Backspace (unreliable)                     |
+-------------------------+--------------------------------------------+
| .. data:: KEY_F0        | Function keys.  Up to 64 function keys are |
|                         | supported.                                 |
+-------------------------+--------------------------------------------+
| .. data:: KEY_Fn        | Value of function key *n*                  |
+-------------------------+--------------------------------------------+
| .. data:: KEY_DL        | Delete line                                |
+-------------------------+--------------------------------------------+
| .. data:: KEY_IL        | Insert line                                |
+-------------------------+--------------------------------------------+
| .. data:: KEY_DC        | Delete character                           |
+-------------------------+--------------------------------------------+
| .. data:: KEY_IC        | Insert char or enter insert mode           |
+-------------------------+--------------------------------------------+
| .. data:: KEY_EIC       | Exit insert char mode                      |
+-------------------------+--------------------------------------------+
| .. data:: KEY_CLEAR     | Clear screen                               |
+-------------------------+--------------------------------------------+
| .. data:: KEY_EOS       | Clear to end of screen                     |
+-------------------------+--------------------------------------------+
| .. data:: KEY_EOL       | Clear to end of line                       |
+-------------------------+--------------------------------------------+
| .. data:: KEY_SF        | Scroll 1 line forward                      |
+-------------------------+--------------------------------------------+
| .. data:: KEY_SR        | Scroll 1 line backward (reverse)           |
+-------------------------+--------------------------------------------+
| .. data:: KEY_NPAGE     | Next page                                  |
+-------------------------+--------------------------------------------+
| .. data:: KEY_PPAGE     | Previous page                              |
+-------------------------+--------------------------------------------+
| .. data:: KEY_STAB      | Set tab                                    |
+-------------------------+--------------------------------------------+
| .. data:: KEY_CTAB      | Clear tab                                  |
+-------------------------+--------------------------------------------+
| .. data:: KEY_CATAB     | Clear all tabs                             |
+-------------------------+--------------------------------------------+
| .. data:: KEY_ENTER     | Enter or send (unreliable)                 |
+-------------------------+--------------------------------------------+
| .. data:: KEY_SRESET    | Soft (partial) reset (unreliable)          |
+-------------------------+--------------------------------------------+
| .. data:: KEY_RESET     | Reset or hard reset (unreliable)           |
+-------------------------+--------------------------------------------+
| .. data:: KEY_PRINT     | Print                                      |
+-------------------------+--------------------------------------------+
| .. data:: KEY_LL        | Home down or bottom (lower left)           |
+-------------------------+--------------------------------------------+
| .. data:: KEY_A1        | Upper left of keypad                       |
+-------------------------+--------------------------------------------+
| .. data:: KEY_A3        | Upper right of keypad                      |
+-------------------------+--------------------------------------------+
| .. data:: KEY_B2        | Center of keypad                           |
+-------------------------+--------------------------------------------+
| .. data:: KEY_C1        | Lower left of keypad                       |
+-------------------------+--------------------------------------------+
| .. data:: KEY_C3        | Lower right of keypad                      |
+-------------------------+--------------------------------------------+
| .. data:: KEY_BTAB      | Back tab                                   |
+-------------------------+--------------------------------------------+
| .. data:: KEY_BEG       | Beg (beginning)                            |
+-------------------------+--------------------------------------------+
| .. data:: KEY_CANCEL    | Cancel                                     |
+-------------------------+--------------------------------------------+
| .. data:: KEY_CLOSE     | Close                                      |
+-------------------------+--------------------------------------------+
| .. data:: KEY_COMMAND   | Cmd (command)                              |
+-------------------------+--------------------------------------------+
| .. data:: KEY_COPY      | Copy                                       |
+-------------------------+--------------------------------------------+
| .. data:: KEY_CREATE    | Create                                     |
+-------------------------+--------------------------------------------+
| .. data:: KEY_END       | End                                        |
+-------------------------+--------------------------------------------+
| .. data:: KEY_EXIT      | Exit                                       |
+-------------------------+--------------------------------------------+
| .. data:: KEY_FIND      | Find                                       |
+-------------------------+--------------------------------------------+
| .. data:: KEY_HELP      | Help                                       |
+-------------------------+--------------------------------------------+
| .. data:: KEY_MARK      | Mark                                       |
+-------------------------+--------------------------------------------+
| .. data:: KEY_MESSAGE   | Message                                    |
+-------------------------+--------------------------------------------+
| .. data:: KEY_MOVE      | Move                                       |
+-------------------------+--------------------------------------------+
| .. data:: KEY_NEXT      | Next                                       |
+-------------------------+--------------------------------------------+
| .. data:: KEY_OPEN      | Open                                       |
+-------------------------+--------------------------------------------+
| .. data:: KEY_OPTIONS   | Options                                    |
+-------------------------+--------------------------------------------+
| .. data:: KEY_PREVIOUS  | Prev (previous)                            |
+-------------------------+--------------------------------------------+
| .. data:: KEY_REDO      | Redo                                       |
+-------------------------+--------------------------------------------+
| .. data:: KEY_REFERENCE | Ref (reference)                            |
+-------------------------+--------------------------------------------+
| .. data:: KEY_REFRESH   | Refresh                                    |
+-------------------------+--------------------------------------------+
| .. data:: KEY_REPLACE   | Replace                                    |
+-------------------------+--------------------------------------------+
| .. data:: KEY_RESTART   | Restart                                    |
+-------------------------+--------------------------------------------+
| .. data:: KEY_RESUME    | Resume                                     |
+-------------------------+--------------------------------------------+
| .. data:: KEY_SAVE      | Save                                       |
+-------------------------+--------------------------------------------+
| .. data:: KEY_SBEG      | Shifted Beg (beginning)                    |
+-------------------------+--------------------------------------------+
| .. data:: KEY_SCANCEL   | Shifted Cancel                             |
+-------------------------+--------------------------------------------+
| .. data:: KEY_SCOMMAND  | Shifted Command                            |
+-------------------------+--------------------------------------------+
| .. data:: KEY_SCOPY     | Shifted Copy                               |
+-------------------------+--------------------------------------------+
| .. data:: KEY_SCREATE   | Shifted Create                             |
+-------------------------+--------------------------------------------+
| .. data:: KEY_SDC       | Shifted Delete char                        |
+-------------------------+--------------------------------------------+
| .. data:: KEY_SDL       | Shifted Delete line                        |
+-------------------------+--------------------------------------------+
| .. data:: KEY_SELECT    | Select                                     |
+-------------------------+--------------------------------------------+
| .. data:: KEY_SEND      | Shifted End                                |
+-------------------------+--------------------------------------------+
| .. data:: KEY_SEOL      | Shifted Clear line                         |
+-------------------------+--------------------------------------------+
| .. data:: KEY_SEXIT     | Shifted Exit                               |
+-------------------------+--------------------------------------------+
| .. data:: KEY_SFIND     | Shifted Find                               |
+-------------------------+--------------------------------------------+
| .. data:: KEY_SHELP     | Shifted Help                               |
+-------------------------+--------------------------------------------+
| .. data:: KEY_SHOME     | Shifted Home                               |
+-------------------------+--------------------------------------------+
| .. data:: KEY_SIC       | Shifted Input                              |
+-------------------------+--------------------------------------------+
| .. data:: KEY_SLEFT     | Shifted Left arrow                         |
+-------------------------+--------------------------------------------+
| .. data:: KEY_SMESSAGE  | Shifted Message                            |
+-------------------------+--------------------------------------------+
| .. data:: KEY_SMOVE     | Shifted Move                               |
+-------------------------+--------------------------------------------+
| .. data:: KEY_SNEXT     | Shifted Next                               |
+-------------------------+--------------------------------------------+
| .. data:: KEY_SOPTIONS  | Shifted Options                            |
+-------------------------+--------------------------------------------+
| .. data:: KEY_SPREVIOUS | Shifted Prev                               |
+-------------------------+--------------------------------------------+
| .. data:: KEY_SPRINT    | Shifted Print                              |
+-------------------------+--------------------------------------------+
| .. data:: KEY_SREDO     | Shifted Redo                               |
+-------------------------+--------------------------------------------+
| .. data:: KEY_SREPLACE  | Shifted Replace                            |
+-------------------------+--------------------------------------------+
| .. data:: KEY_SRIGHT    | Shifted Right arrow                        |
+-------------------------+--------------------------------------------+
| .. data:: KEY_SRSUME    | Shifted Resume                             |
+-------------------------+--------------------------------------------+
| .. data:: KEY_SSAVE     | Shifted Save                               |
+-------------------------+--------------------------------------------+
| .. data:: KEY_SSUSPEND  | Shifted Suspend                            |
+-------------------------+--------------------------------------------+
| .. data:: KEY_SUNDO     | Shifted Undo                               |
+-------------------------+--------------------------------------------+
| .. data:: KEY_SUSPEND   | Suspend                                    |
+-------------------------+--------------------------------------------+
| .. data:: KEY_UNDO      | Undo                                       |
+-------------------------+--------------------------------------------+
| .. data:: KEY_MOUSE     | Mouse event has occurred                   |
+-------------------------+--------------------------------------------+
| .. data:: KEY_RESIZE    | Terminal resize event                      |
+-------------------------+--------------------------------------------+
| .. data:: KEY_MAX       | Maximum key value                          |
+-------------------------+--------------------------------------------+

On VT100s and their software emulations, such as X terminal emulators, there are
normally at least four function keys (`KEY_F1`, `KEY_F2`,
`KEY_F3`, `KEY_F4`) available, and the arrow keys mapped to
`KEY_UP`, `KEY_DOWN`, `KEY_LEFT` and `KEY_RIGHT` in
the obvious way.  If your machine has a PC keyboard, it is safe to expect arrow
keys and twelve function keys (older PC keyboards may have only ten function
keys); also, the following keypad mappings are standard:

+------------------+-----------+
| Keycap           | Constant  |
+==================+===========+
| `Insert`    | KEY_IC    |
+------------------+-----------+
| `Delete`    | KEY_DC    |
+------------------+-----------+
| `Home`      | KEY_HOME  |
+------------------+-----------+
| `End`       | KEY_END   |
+------------------+-----------+
| `Page Up`   | KEY_PPAGE |
+------------------+-----------+
| `Page Down` | KEY_NPAGE |
+------------------+-----------+

### Alternate character set

The following table lists characters from the alternate character set. These are
inherited from the VT100 terminal, and will generally be  available on software
emulations such as X terminals.  When there is no graphic available, curses
falls back on a crude printable ASCII approximation.

Every character has two names.
The `ACS_*` code is an integer character, restricted to the 8-bit
alternate character set of the terminal.
The `WACS_*` code is the same character as a `complexchar` cell,
which is not restricted to the alternate character set.

**Note:**

   These are available only after `initscr` has  been called.
   The `WACS_*` codes are only available if Python is built with
   wide character support.

New in version 3.16
   The `WACS_*` codes.

+------------------------+-------------------------+------------------------------------------+
| ACS code               | WACS code               | Meaning                                  |
+========================+=========================+==========================================+
| .. data:: ACS_BBSS     | .. data:: WACS_BBSS     | alternate name for upper-right corner    |
+------------------------+-------------------------+------------------------------------------+
| .. data:: ACS_BLOCK    | .. data:: WACS_BLOCK    | solid square block                       |
+------------------------+-------------------------+------------------------------------------+
| .. data:: ACS_BOARD    | .. data:: WACS_BOARD    | board of squares                         |
+------------------------+-------------------------+------------------------------------------+
| .. data:: ACS_BSBS     | .. data:: WACS_BSBS     | alternate name for horizontal line       |
+------------------------+-------------------------+------------------------------------------+
| .. data:: ACS_BSSB     | .. data:: WACS_BSSB     | alternate name for upper-left corner     |
+------------------------+-------------------------+------------------------------------------+
| .. data:: ACS_BSSS     | .. data:: WACS_BSSS     | alternate name for top tee               |
+------------------------+-------------------------+------------------------------------------+
| .. data:: ACS_BTEE     | .. data:: WACS_BTEE     | bottom tee                               |
+------------------------+-------------------------+------------------------------------------+
| .. data:: ACS_BULLET   | .. data:: WACS_BULLET   | bullet                                   |
+------------------------+-------------------------+------------------------------------------+
| .. data:: ACS_CKBOARD  | .. data:: WACS_CKBOARD  | checker board (stipple)                  |
+------------------------+-------------------------+------------------------------------------+
| .. data:: ACS_DARROW   | .. data:: WACS_DARROW   | arrow pointing down                      |
+------------------------+-------------------------+------------------------------------------+
| .. data:: ACS_DEGREE   | .. data:: WACS_DEGREE   | degree symbol                            |
+------------------------+-------------------------+------------------------------------------+
| .. data:: ACS_DIAMOND  | .. data:: WACS_DIAMOND  | diamond                                  |
+------------------------+-------------------------+------------------------------------------+
| .. data:: ACS_GEQUAL   | .. data:: WACS_GEQUAL   | greater-than-or-equal-to                 |
+------------------------+-------------------------+------------------------------------------+
| .. data:: ACS_HLINE    | .. data:: WACS_HLINE    | horizontal line                          |
+------------------------+-------------------------+------------------------------------------+
| .. data:: ACS_LANTERN  | .. data:: WACS_LANTERN  | lantern symbol                           |
+------------------------+-------------------------+------------------------------------------+
| .. data:: ACS_LARROW   | .. data:: WACS_LARROW   | left arrow                               |
+------------------------+-------------------------+------------------------------------------+
| .. data:: ACS_LEQUAL   | .. data:: WACS_LEQUAL   | less-than-or-equal-to                    |
+------------------------+-------------------------+------------------------------------------+
| .. data:: ACS_LLCORNER | .. data:: WACS_LLCORNER | lower-left corner                        |
+------------------------+-------------------------+------------------------------------------+
| .. data:: ACS_LRCORNER | .. data:: WACS_LRCORNER | lower-right corner                       |
+------------------------+-------------------------+------------------------------------------+
| .. data:: ACS_LTEE     | .. data:: WACS_LTEE     | left tee                                 |
+------------------------+-------------------------+------------------------------------------+
| .. data:: ACS_NEQUAL   | .. data:: WACS_NEQUAL   | not-equal sign                           |
+------------------------+-------------------------+------------------------------------------+
| .. data:: ACS_PI       | .. data:: WACS_PI       | letter pi                                |
+------------------------+-------------------------+------------------------------------------+
| .. data:: ACS_PLMINUS  | .. data:: WACS_PLMINUS  | plus-or-minus sign                       |
+------------------------+-------------------------+------------------------------------------+
| .. data:: ACS_PLUS     | .. data:: WACS_PLUS     | big plus sign                            |
+------------------------+-------------------------+------------------------------------------+
| .. data:: ACS_RARROW   | .. data:: WACS_RARROW   | right arrow                              |
+------------------------+-------------------------+------------------------------------------+
| .. data:: ACS_RTEE     | .. data:: WACS_RTEE     | right tee                                |
+------------------------+-------------------------+------------------------------------------+
| .. data:: ACS_S1       | .. data:: WACS_S1       | scan line 1                              |
+------------------------+-------------------------+------------------------------------------+
| .. data:: ACS_S3       | .. data:: WACS_S3       | scan line 3                              |
+------------------------+-------------------------+------------------------------------------+
| .. data:: ACS_S7       | .. data:: WACS_S7       | scan line 7                              |
+------------------------+-------------------------+------------------------------------------+
| .. data:: ACS_S9       | .. data:: WACS_S9       | scan line 9                              |
+------------------------+-------------------------+------------------------------------------+
| .. data:: ACS_SBBS     | .. data:: WACS_SBBS     | alternate name for lower-right corner    |
+------------------------+-------------------------+------------------------------------------+
| .. data:: ACS_SBSB     | .. data:: WACS_SBSB     | alternate name for vertical line         |
+------------------------+-------------------------+------------------------------------------+
| .. data:: ACS_SBSS     | .. data:: WACS_SBSS     | alternate name for right tee             |
+------------------------+-------------------------+------------------------------------------+
| .. data:: ACS_SSBB     | .. data:: WACS_SSBB     | alternate name for lower-left corner     |
+------------------------+-------------------------+------------------------------------------+
| .. data:: ACS_SSBS     | .. data:: WACS_SSBS     | alternate name for bottom tee            |
+------------------------+-------------------------+------------------------------------------+
| .. data:: ACS_SSSB     | .. data:: WACS_SSSB     | alternate name for left tee              |
+------------------------+-------------------------+------------------------------------------+
| .. data:: ACS_SSSS     | .. data:: WACS_SSSS     | alternate name for crossover or big plus |
+------------------------+-------------------------+------------------------------------------+
| .. data:: ACS_STERLING | .. data:: WACS_STERLING | pound sterling                           |
+------------------------+-------------------------+------------------------------------------+
| .. data:: ACS_TTEE     | .. data:: WACS_TTEE     | top tee                                  |
+------------------------+-------------------------+------------------------------------------+
| .. data:: ACS_UARROW   | .. data:: WACS_UARROW   | up arrow                                 |
+------------------------+-------------------------+------------------------------------------+
| .. data:: ACS_ULCORNER | .. data:: WACS_ULCORNER | upper-left corner                        |
+------------------------+-------------------------+------------------------------------------+
| .. data:: ACS_URCORNER | .. data:: WACS_URCORNER | upper-right corner                       |
+------------------------+-------------------------+------------------------------------------+
| .. data:: ACS_VLINE    | .. data:: WACS_VLINE    | vertical line                            |
+------------------------+-------------------------+------------------------------------------+

The following table lists the double-line and thick-line characters.
They have no `ACS_*` counterpart, and are not provided by every implementation.
As in the table above, the alternate name spells out the four sides of the
character, clockwise from the top:
`B` for a blank side, `S` for a single line, `D` for a double line and
`T` for a thick line.

+---------------------------+---------------------+--------------------------------+
| WACS code                 | Alternate name      | Meaning                        |
+===========================+=====================+================================+
| .. data:: WACS_D_BTEE     | .. data:: WACS_DDBD | double-line bottom tee         |
+---------------------------+---------------------+--------------------------------+
| .. data:: WACS_D_HLINE    | .. data:: WACS_BDBD | double-line horizontal line    |
+---------------------------+---------------------+--------------------------------+
| .. data:: WACS_D_LLCORNER | .. data:: WACS_DDBB | double-line lower-left corner  |
+---------------------------+---------------------+--------------------------------+
| .. data:: WACS_D_LRCORNER | .. data:: WACS_DBBD | double-line lower-right corner |
+---------------------------+---------------------+--------------------------------+
| .. data:: WACS_D_LTEE     | .. data:: WACS_DDDB | double-line left tee           |
+---------------------------+---------------------+--------------------------------+
| .. data:: WACS_D_PLUS     | .. data:: WACS_DDDD | double-line big plus sign      |
+---------------------------+---------------------+--------------------------------+
| .. data:: WACS_D_RTEE     | .. data:: WACS_DBDD | double-line right tee          |
+---------------------------+---------------------+--------------------------------+
| .. data:: WACS_D_TTEE     | .. data:: WACS_BDDD | double-line top tee            |
+---------------------------+---------------------+--------------------------------+
| .. data:: WACS_D_ULCORNER | .. data:: WACS_BDDB | double-line upper-left corner  |
+---------------------------+---------------------+--------------------------------+
| .. data:: WACS_D_URCORNER | .. data:: WACS_BBDD | double-line upper-right corner |
+---------------------------+---------------------+--------------------------------+
| .. data:: WACS_D_VLINE    | .. data:: WACS_DBDB | double-line vertical line      |
+---------------------------+---------------------+--------------------------------+
| .. data:: WACS_T_BTEE     | .. data:: WACS_TTBT | thick-line bottom tee          |
+---------------------------+---------------------+--------------------------------+
| .. data:: WACS_T_HLINE    | .. data:: WACS_BTBT | thick-line horizontal line     |
+---------------------------+---------------------+--------------------------------+
| .. data:: WACS_T_LLCORNER | .. data:: WACS_TTBB | thick-line lower-left corner   |
+---------------------------+---------------------+--------------------------------+
| .. data:: WACS_T_LRCORNER | .. data:: WACS_TBBT | thick-line lower-right corner  |
+---------------------------+---------------------+--------------------------------+
| .. data:: WACS_T_LTEE     | .. data:: WACS_TTTB | thick-line left tee            |
+---------------------------+---------------------+--------------------------------+
| .. data:: WACS_T_PLUS     | .. data:: WACS_TTTT | thick-line big plus sign       |
+---------------------------+---------------------+--------------------------------+
| .. data:: WACS_T_RTEE     | .. data:: WACS_TBTT | thick-line right tee           |
+---------------------------+---------------------+--------------------------------+
| .. data:: WACS_T_TTEE     | .. data:: WACS_BTTT | thick-line top tee             |
+---------------------------+---------------------+--------------------------------+
| .. data:: WACS_T_ULCORNER | .. data:: WACS_BTTB | thick-line upper-left corner   |
+---------------------------+---------------------+--------------------------------+
| .. data:: WACS_T_URCORNER | .. data:: WACS_BBTT | thick-line upper-right corner  |
+---------------------------+---------------------+--------------------------------+
| .. data:: WACS_T_VLINE    | .. data:: WACS_TBTB | thick-line vertical line       |
+---------------------------+---------------------+--------------------------------+

### Mouse buttons

The following table lists mouse button constants used by `getmouse`:

+----------------------------------+---------------------------------------------+
| Mouse button constant            | Meaning                                     |
+==================================+=============================================+
| .. data:: BUTTONn_PRESSED        | Mouse button *n* pressed                    |
+----------------------------------+---------------------------------------------+
| .. data:: BUTTONn_RELEASED       | Mouse button *n* released                   |
+----------------------------------+---------------------------------------------+
| .. data:: BUTTONn_CLICKED        | Mouse button *n* clicked                    |
+----------------------------------+---------------------------------------------+
| .. data:: BUTTONn_DOUBLE_CLICKED | Mouse button *n* double clicked             |
+----------------------------------+---------------------------------------------+
| .. data:: BUTTONn_TRIPLE_CLICKED | Mouse button *n* triple clicked             |
+----------------------------------+---------------------------------------------+
| .. data:: BUTTON_SHIFT           | Shift was down during button state change   |
+----------------------------------+---------------------------------------------+
| .. data:: BUTTON_CTRL            | Control was down during button state change |
+----------------------------------+---------------------------------------------+
| .. data:: BUTTON_ALT             | Alt was down during button state change     |
+----------------------------------+---------------------------------------------+

Changed in version 3.10
   The `BUTTON5_*` constants are now exposed if they are provided by the
   underlying curses library.

### Colors

The following table lists the predefined colors:

+-------------------------+----------------------------+
| Constant                | Color                      |
+=========================+============================+
| .. data:: COLOR_BLACK   | Black                      |
+-------------------------+----------------------------+
| .. data:: COLOR_BLUE    | Blue                       |
+-------------------------+----------------------------+
| .. data:: COLOR_CYAN    | Cyan (light greenish blue) |
+-------------------------+----------------------------+
| .. data:: COLOR_GREEN   | Green                      |
+-------------------------+----------------------------+
| .. data:: COLOR_MAGENTA | Magenta (purplish red)     |
+-------------------------+----------------------------+
| .. data:: COLOR_RED     | Red                        |
+-------------------------+----------------------------+
| .. data:: COLOR_WHITE   | White                      |
+-------------------------+----------------------------+
| .. data:: COLOR_YELLOW  | Yellow                     |
+-------------------------+----------------------------+

---
Source: Python documentation, https://docs.python.org/3/library/curses.html. Licence: PSF License 2, examples 0BSD.
