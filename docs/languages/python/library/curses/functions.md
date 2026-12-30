# curses --- Terminal handling for character-cell displays: Functions

The module `curses` defines the following exception:

**`error`**

   Exception raised when a curses library function returns an error.

**Note:**

   Whenever *x* or *y* arguments to a function or a method are optional, they
   default to the current cursor location. Whenever *attr* is optional, it defaults
   to `A_NORMAL`.

The module `curses` defines the following functions:

### Initialization and termination

**`initscr()`**

   Initialize the library. Return a `window` object
   which represents the whole screen.

   See `setupterm` for a caveat about calling it before this function.

   **Note:**

      If there is an error opening the terminal, the underlying curses library may
      cause the interpreter to exit.

**`endwin()`**

   De-initialize the library, and return terminal to normal status.

**`isendwin()`**

   Return `True` if `endwin` has been called (that is, the  curses library has
   been deinitialized).

**`newterm(type=None, fd=None, infd=None, /)`**

   Initialize a new terminal in addition to the one initialized by
   `initscr`,
   and return a `screen` for it.
   This allows a program to drive more than one terminal.

   *type* is the terminal name, as in `setupterm`;
   if `None`, the value of the `TERM` environment variable is used.
   *fd* and *infd* are the output and input files for the terminal:
   either a file object or a file descriptor.
   They default to `sys.stdout` and `sys.stdin`.

   The new screen becomes the current one.
   Use `set_term` to switch between screens.

   See `setupterm` for a caveat about calling it before this function.

   Some curses libraries, such as some builds of ncurses older than 6.1,
   support only one screen;
   with them, creating a second screen raises `error`.

   New in version 3.16

**`new_prescr()`**

   Return a new `screen`
   that can be used to call functions that affect global state
   before `initscr` or `newterm` is called.
   See `newterm` for a limitation of some curses libraries.

   Availability: if the underlying curses library provides `new_prescr()`.

   New in version 3.16

**`set_term(screen, /)`**

   Make *screen*, a `screen` returned by
   `newterm`, the current terminal,
   and return the previously current screen.
   Returns `None` if the previous screen was the one created by
   `initscr`.
   Raises `error` if *screen* has no terminal,
   as is the case for a screen returned by `new_prescr`.

   New in version 3.16

**`wrapper(func, /, *args, **kwargs)`**

   Initialize curses and call another callable object, *func*, which should be the
   rest of your curses-using application.  If the application raises an exception,
   this function will restore the terminal to a sane state before re-raising the
   exception and generating a traceback.  The callable object *func* is then passed
   the main window 'stdscr' as its first argument, followed by any other arguments
   passed to `wrapper`.  Before calling *func*, `wrapper` turns on
   cbreak mode, turns off echo, enables the terminal keypad, and initializes colors
   if the terminal has color support.  On exit (whether normally or by exception)
   it restores cooked mode, turns on echo, and disables the terminal keypad.

### Terminal mode control

**`def_prog_mode()`**

   Save the current terminal mode as the "program" mode, the mode when the running
   program is using curses.  (Its counterpart is the "shell" mode, for when the
   program is not in curses.)  Subsequent calls to `reset_prog_mode` will
   restore this mode.

**`def_shell_mode()`**

   Save the current terminal mode as the "shell" mode, the mode when the running
   program is not using curses.  (Its counterpart is the "program" mode, when the
   program is using curses capabilities.) Subsequent calls to
   `reset_shell_mode` will restore this mode.

**`reset_prog_mode()`**

   Restore the  terminal  to "program" mode, as previously saved  by
   `def_prog_mode`.

**`reset_shell_mode()`**

   Restore the  terminal  to "shell" mode, as previously saved  by
   `def_shell_mode`.

**`savetty()`**

   Save the current state of the terminal modes in a buffer, usable by
   `resetty`.

**`resetty()`**

   Restore the state of the terminal modes to what it was at the last call to
   `savetty`.

**`curs_set(visibility)`**

   Set the cursor state.  *visibility* can be set to `0`, `1`, or `2`, for invisible,
   normal, or very visible.  If the terminal supports the visibility requested, return the
   previous cursor state; otherwise raise an exception.  On many
   terminals, the "visible" mode is an underline cursor and the "very visible" mode
   is a block cursor.

**`getsyx()`**

   Return the current coordinates of the virtual screen cursor as a tuple
   `(y, x)`.  If `leaveok` is currently `True`, then return `(-1, -1)`.

**`setsyx(y, x)`**

   Set the virtual screen cursor to *y*, *x*. If *y* and *x* are both `-1`, then
   `leaveok` is set `True`.

**`doupdate()`**

   Update the physical screen.  The curses library keeps two data structures, one
   representing the current physical screen contents and a virtual screen
   representing the desired next state.  The `doupdate` function updates the
   physical screen to match the virtual screen.

   The virtual screen may be updated by a `window.noutrefresh` call after write
   operations such as `window.addstr` have been performed on a window.  The normal
   `window.refresh` call is simply `noutrefresh` followed by `doupdate`;
   if you have to update multiple windows, you can speed performance and perhaps
   reduce screen flicker by issuing `noutrefresh` calls on all windows,
   followed by a single `doupdate`.

### Input options

**`cbreak()`**

   Enter cbreak mode.  In cbreak mode (sometimes called "rare" mode) normal tty
   line buffering is turned off and characters are available to be read one by one.
   However, unlike raw mode, special characters (interrupt, quit, suspend, and flow
   control) retain their effects on the tty driver and calling program.  Calling
   first `raw` then `cbreak` leaves the terminal in cbreak mode.

**`nocbreak()`**

   Leave cbreak mode.  Return to normal "cooked" mode with line buffering.

**`echo()`**

   Enter echo mode.  In echo mode, each character input is echoed to the screen as
   it is entered.

**`noecho()`**

   Leave echo mode.  Echoing of input characters is turned off.

**`raw()`**

   Enter raw mode.  In raw mode, normal line buffering and  processing of
   interrupt, quit, suspend, and flow control keys are turned off; characters are
   presented to curses input functions one by one.

**`noraw()`**

   Leave raw mode. Return to normal "cooked" mode with line buffering.

**`halfdelay(tenths)`**

   Used for half-delay mode, which is similar to cbreak mode in that characters
   typed by the user are immediately available to the program. However, after
   blocking for *tenths* tenths of seconds, if nothing has been typed,
   `window.getch` returns `-1`, while `window.getkey` and
   `window.get_wch` raise `curses.error`.
   The value of *tenths* must be a number between `1` and `255`.
   Use `nocbreak` to leave half-delay mode.

**`meta(flag)`**

   If *flag* is `True`, allow 8-bit characters to be input.  If
   *flag* is `False`,  allow only 7-bit chars.

**`nl(flag=True)`**

   Enter newline mode.  This mode translates the return key into newline on input,
   and translates newline into return and line-feed on output. Newline mode is
   initially on.

   If *flag* is `False`, the effect is the same as calling `nonl`.

**`nonl()`**

   Leave newline mode.  Disable translation of return into newline on input, and
   disable low-level translation of newline into newline/return on output (but this
   does not change the behavior of `addch('\n')`, which always does the
   equivalent of return and line feed on the virtual screen).  With translation
   off, curses can sometimes speed up vertical motion a little; also, it will be
   able to detect the return key on input.

**`intrflush(flag)`**

   If *flag* is `True`, pressing an interrupt key (interrupt, break, or quit)
   will flush all output in the terminal driver queue.  If *flag* is `False`,
   no flushing is done.

**`qiflush([flag])`**

   If *flag* is `False`, the effect is the same as calling `noqiflush`. If
   *flag* is `True`, or no argument is provided, the queues will be flushed when
   these control characters are read.

**`noqiflush()`**

   When the `noqiflush` routine is used, normal flush of input and output queues
   associated with the `INTR`, `QUIT` and `SUSP` characters will not be done.  You may
   want to call `noqiflush` in a signal handler if you want output to
   continue as though the interrupt had not occurred, after the handler exits.

**`typeahead(fd)`**

   Specify that the file descriptor *fd* be used for typeahead checking.  If *fd*
   is `-1`, then no typeahead checking is done.

   The curses library does "line-breakout optimization" by looking for typeahead
   periodically while updating the screen.  If input is found, and it is coming
   from a tty, the current update is postponed until `window.refresh` or
   `doupdate` is called again, allowing faster response to commands typed
   in advance. This function allows specifying a different file descriptor for
   typeahead checking.

**`is_cbreak()`**

   Return `True` if cbreak mode (see `cbreak`) is enabled,
   `False` otherwise.
   Availability: ncurses 6.5 or later.

   New in version 3.16

**`is_echo()`**

   Return `True` if echo mode (see `echo`) is enabled,
   `False` otherwise.
   Availability: ncurses 6.5 or later.

   New in version 3.16

**`is_nl()`**

   Return `True` if nl mode (see `nl`) is enabled, `False` otherwise.
   Availability: ncurses 6.5 or later.

   New in version 3.16

**`is_raw()`**

   Return `True` if raw mode (see `raw`) is enabled,
   `False` otherwise.
   Availability: ncurses 6.5 or later.

   New in version 3.16

### Keyboard input

**`ungetch(ch)`**

   Push *ch* so the next `window.getch` or `window.get_wch` will
   return it.

   *ch* may be an integer (a key code or the code of an encoded byte), a byte,
   or a string of length 1.  A one-character string is pushed like
   `unget_wch`; on a narrow build it must encode to a single byte.

   **Note:**

      Only one *ch* can be pushed before `getch` is called.

   Changed in version 3.16
      A one-character string argument is no longer required to encode to a single
      byte, except on a narrow build.

**`unget_wch(ch)`**

   Push *ch* so the next `window.get_wch` will return it.

   *ch* may be an integer (a character code, not a key code) or a string of
   length 1.

   **Note:**

      Only one *ch* can be pushed before `get_wch` is called.

   New in version 3.3

   Changed in version 3.16
      Also available on a narrow build, where *ch* must encode to a single byte
      (an 8-bit locale).

**`flushinp()`**

   Flush all input buffers.  This throws away any  typeahead  that  has been typed
   by the user and has not yet been processed by the program.

**`has_key(ch)`**

   Take a key value *ch*, and return `True` if the current terminal type recognizes
   a key with that value.

**`keyname(k)`**

   Return the name of the key numbered *k* as a bytes object.  The name of a key generating printable
   ASCII character is the key's character.  The name of a control-key combination
   is a two-byte bytes object consisting of a caret (`b'^'`) followed by the corresponding
   printable ASCII character.  The name of an alt-key combination (128--255) is a
   bytes object consisting of the prefix `b'M-'` followed by the name of the corresponding
   ASCII character.

   Raise a `ValueError` if *k* is negative.

**`define_key(definition, keycode)`**

   Define an escape sequence *definition*, a string, as a key that generates
   the key code *keycode*, so that `curses` interprets it like one of the
   keys predefined in the terminal database.

   If *definition* is `None`, any existing binding for *keycode* is removed.
   If *keycode* is zero or negative, any existing binding for *definition* is
   removed.

   New in version 3.16

**`key_defined(definition)`**

   Return the key code bound to the escape sequence *definition*, a string,
   `0` if no key code is bound to it, or `-1` if *definition* is a prefix
   of a longer bound sequence (and so is ambiguous).

   New in version 3.16

**`keyok(keycode, enable)`**

   Enable (if *enable* is true) or disable (otherwise) interpretation of the
   key code *keycode*.  Unlike `window.keypad`, this affects a single
   key code rather than all of them.

   New in version 3.16

### Mouse

**`getmouse()`**

   After `window.getch` returns `KEY_MOUSE` to signal a mouse event, this
   method should be called to retrieve the queued mouse event, represented as a
   5-tuple `(id, x, y, z, bstate)`. *id* is an ID value used to distinguish
   multiple devices, and *x*, *y*, *z* are the event's coordinates.  (*z* is
   currently unused.)  *bstate* is an integer value whose bits will be set to
   indicate the type of event, and will be the bitwise OR of one or more of the
   following constants, where *n* is the button number from 1 to 5:
   `BUTTONn_PRESSED`, `BUTTONn_RELEASED`, `BUTTONn_CLICKED`,
   `BUTTONn_DOUBLE_CLICKED`, `BUTTONn_TRIPLE_CLICKED`,
   `BUTTON_SHIFT`, `BUTTON_CTRL`, `BUTTON_ALT`.

   Changed in version 3.10
      The `BUTTON5_*` constants are now exposed if they are provided by the
      underlying curses library.

**`ungetmouse(id, x, y, z, bstate)`**

   Push a `KEY_MOUSE` event onto the input queue, associating the given
   state data with it.

**`mousemask(mousemask)`**

   Set the mouse events to be reported, and return a tuple ``(availmask,
   oldmask)``.   *availmask* indicates which of the specified mouse events can be
   reported; on complete failure it returns `0`.  *oldmask* is the previous value of
   the mouse event mask.  If this function is never called, no mouse
   events are ever reported.

**`mouseinterval(interval)`**

   Set the maximum time in milliseconds that can elapse between press and release
   events in order for them to be recognized as a click, and return the previous
   interval value.  The default value is 166 milliseconds, or one sixth of a second.
   Use a negative *interval* to obtain the interval value without changing it.

**`has_mouse()`**

   Return `True` if the mouse driver has been successfully initialized.

   Availability: if the underlying curses library provides `has_mouse()`.

   New in version 3.16

### Color

**`start_color()`**

   Must be called if the programmer wants to use colors, and before any other color
   manipulation routine is called.  It is good practice to call this routine right
   after `initscr`.

   `start_color` initializes eight basic colors (black, red,  green, yellow,
   blue, magenta, cyan, and white), and two global variables in the `curses`
   module, `COLORS` and `COLOR_PAIRS`, containing the maximum number
   of colors and color-pairs the terminal can support.  It also restores the colors
   on the terminal to the values they had when the terminal was just turned on.

**`has_colors()`**

   Return `True` if the terminal can display colors; otherwise, return `False`.

**`has_extended_color_support()`**

   Return `True` if the module supports extended colors; otherwise, return
   `False`. Extended color support allows more than 256 color pairs for
   terminals that support more than 16 colors (for example, xterm-256color).

   Extended color support requires ncurses version 6.1 or later.

   New in version 3.10

**`can_change_color()`**

   Return `True` or `False`, depending on whether the programmer can change the colors
   displayed by the terminal.

**`init_color(color_number, r, g, b)`**

   Change the definition of a color, taking the number of the color to be changed
   followed by three RGB values (for the amounts of red, green, and blue
   components).  The value of *color_number* must be between `0` and
   `COLORS - 1`.  Each of *r*, *g*, *b*, must be a value between `0` and
   `1000`.  When `init_color` is used, all occurrences of that color on the
   screen immediately change to the new definition.  This function is a no-op on
   most terminals; it is active only if `can_change_color` returns `True`.

**`color_content(color_number)`**

   Return the intensity of the red, green, and blue (RGB) components in the color
   *color_number*, which must be between `0` and `COLORS - 1`.  Return a 3-tuple,
   containing the R,G,B values for the given color, which will be between
   `0` (no component) and `1000` (maximum amount of component).  Raise an
   exception if the color is not supported.

**`init_pair(pair_number, fg, bg)`**

   Change the definition of a color-pair.  It takes three arguments: the number of
   the color-pair to be changed, the foreground color number, and the background
   color number.  The value of *pair_number* must be between `1` and
   `COLOR_PAIRS - 1` (the `0` color pair can only be changed by
   `use_default_colors` and `assume_default_colors`).
   The value of *fg* and *bg* arguments must be between `0` and
   `COLORS - 1`, or, after calling `use_default_colors` or
   `assume_default_colors`, `-1`.
   If the color-pair was previously initialized, the screen is
   refreshed and all occurrences of that color-pair are changed to the new
   definition.

**`pair_content(pair_number)`**

   Return a tuple `(fg, bg)` containing the colors for the requested color pair.
   The value of *pair_number* must be between `0` and `COLOR_PAIRS - 1`.

**`color_pair(pair_number)`**

   Return the attribute value for displaying text in the specified color pair.
   Only color pairs that fit in the color-pair field of the returned value can
   be represented (usually the first 256); a larger *pair_number* raises
   `OverflowError` rather than being silently masked to a different pair.
   Use `window.color_set` or `window.attr_set` to display higher
   pairs.  This attribute value can be combined with `A_STANDOUT`,
   `A_REVERSE`, and the other `A_\*` attributes.
   `pair_number` is the counterpart to this function.

**`pair_number(attr)`**

   Return the number of the color-pair set by the attribute value *attr*.
   `color_pair` is the counterpart to this function.

**`use_default_colors()`**

   Equivalent to `assume_default_colors(-1, -1)`.

**`assume_default_colors(fg, bg, /)`**

   Allow use of default values for colors on terminals supporting this feature.
   Use this to support transparency in your application.

   * Assign terminal default foreground/background colors to color number `-1`.
     So `init_pair(x, COLOR_RED, -1)` will initialize pair *x* as red
     on default background and `init_pair(x, -1, COLOR_BLUE)` will
     initialize pair *x* as default foreground on blue.

   * Change the definition of the color-pair `0` to `(fg, bg)`.

   This is an ncurses extension.

   New in version 3.14

**`alloc_pair(fg, bg)`**

   Allocate a color pair for foreground color *fg* and background color *bg*,
   and return its number.  If a color pair for the same combination of colors
   already exists, return its number.  Otherwise allocate a new color pair and
   return its number.

   This function is only available if Python was built against a wide-character
   version of the underlying curses library with extended-color support (see
   `has_extended_color_support`).

   New in version 3.16

**`free_pair(pair_number)`**

   Free the color pair *pair_number*, which must have been allocated by
   `alloc_pair`.  The pair must not be in use.

   This function is only available if Python was built against a wide-character
   version of the underlying curses library with extended-color support (see
   `has_extended_color_support`).

   New in version 3.16

**`find_pair(fg, bg)`**

   Return the number of a color pair for foreground color *fg* and background
   color *bg*, or `-1` if no color pair for this combination of colors has
   been allocated.

   This function is only available if Python was built against a wide-character
   version of the underlying curses library with extended-color support (see
   `has_extended_color_support`).

   New in version 3.16

**`reset_color_pairs()`**

   Discard all color-pair definitions, releasing the color pairs allocated by
   `init_pair` and `alloc_pair`.

   This function is only available if Python was built against a wide-character
   version of the underlying curses library with extended-color support (see
   `has_extended_color_support`).

   New in version 3.16

### Windows and pads

**`newwin(nlines, ncols)`**

              newwin(nlines, ncols, begin_y, begin_x)

   Return a new `window`, whose left-upper corner
   is at  `(begin_y, begin_x)`, and whose height/width is  *nlines*/*ncols*.

   By default, the window will extend from the  specified position to the lower
   right corner of the screen.

**`newpad(nlines, ncols)`**

   Create and return a pointer to a new pad data structure with the given number
   of lines and columns.  Return a pad as a window object.

   A pad is like a window, except that it is not restricted by the screen size, and
   is not necessarily associated with a particular part of the screen.  Pads can be
   used when a large window is needed, and only a part of the window will be on the
   screen at one time.  Automatic refreshes of pads (such as from scrolling or
   echoing of input) do not occur.  The `window.refresh` and `window.noutrefresh`
   methods of a pad require 6 arguments to specify the part of the pad to be
   displayed and the location on the screen to be used for the display. The
   arguments are *pminrow*, *pmincol*, *sminrow*, *smincol*, *smaxrow*, *smaxcol*; the *p*
   arguments refer to the upper-left corner of the pad region to be displayed and
   the *s* arguments define a clipping box on the screen within which the pad region
   is to be displayed.

### Soft labels

The following functions manage *soft-label keys*, a row of labels displayed
along the bottom line of the screen, typically used to label a row of function
keys.  `slk_init` must be called before `initscr` or
`newterm`; it takes one screen line away from the standard window for the
labels.

**`slk_init(fmt=0)`**

   Reserve a screen line for the soft labels and choose their layout.  *fmt*
   selects the arrangement: `0` for 3-2-3 (eight labels), `1` for 4-4
   (eight labels).  Where the underlying curses library supports them, `2`
   gives 4-4-4 (twelve labels) and `3` gives 4-4-4 with an index line.

   Must be called before `initscr` or `newterm`,
   and affects only the screen created next.

   New in version 3.16

**`slk_set(labnum, label, justify)`**

   Set the text of soft label number *labnum*, in the range `1` through `8`
   (or `12` in a twelve-label layout).  *justify* controls how *label* is
   placed within the label: `0` for left, `1` for centered, `2` for right.

   New in version 3.16

**`slk_label(labnum)`**

   Return the current text of soft label number *labnum*, justified as it was
   set, or an empty string if it has no label.

   New in version 3.16

**`slk_refresh()`**

   Update the soft labels on the physical screen, like
   `curses.window.refresh` for a window.

   New in version 3.16

**`slk_noutrefresh()`**

   Update the soft labels on the virtual screen, like
   `window.noutrefresh`.  Use it together with `doupdate` to batch
   screen updates.

   New in version 3.16

**`slk_clear()`**

   Remove the soft labels from the screen.

   New in version 3.16

**`slk_restore()`**

   Restore the soft labels to the screen after a `slk_clear`.

   New in version 3.16

**`slk_touch()`**

   Force all the soft labels to be redrawn by the next `slk_refresh` or
   `slk_noutrefresh`.

   New in version 3.16

**`slk_attron(attr)`**

              slk_attroff(attr)
              slk_attrset(attr)

   Add, remove, or set the attributes used to display the soft labels, given as
   packed `A_*` attributes.

   New in version 3.16

**`slk_attr()`**

   Return the current attributes of the soft labels as packed `A_*`
   attributes.  Availability depends on the underlying curses library.

   New in version 3.16

**`slk_attr_on(attr)`**

              slk_attr_off(attr)

   Turn the given attributes on or off without affecting any others.  Like the
   `attr_*` window methods, these work with the
   `WA_* attributes` rather than packed `A_*`
   attributes.

   New in version 3.16

**`slk_attr_set(attr, pair=0)`**

   Set the attributes and color pair of the soft labels.  *attr* is given as
   `WA_* attributes` and *pair* as a color pair
   number.

   New in version 3.16

**`slk_color(pair)`**

   Set the color pair of the soft labels to color pair number *pair*.

   New in version 3.16

### Saving and restoring

**`getwin(file)`**

   Read window-related data stored in the file by an earlier `window.putwin` call.
   The routine then creates and initializes a new window using that data, returning
   the new window object.  The *file* argument must be a file object opened for
   reading in binary mode.

**`scr_dump(filename)`**

   Write the current contents of the virtual screen to *filename*, which may be
   a string or a `path-like object`.  The file can later be read by
   `scr_restore`, `scr_init` or `scr_set`.  This is the
   whole-screen counterpart of `window.putwin`.

   New in version 3.16

**`scr_restore(filename)`**

   Set the virtual screen to the contents of *filename*, which must have been
   written by `scr_dump`.  The next call to `doupdate` or
   `window.refresh` restores the screen to those contents.

   New in version 3.16

**`scr_init(filename)`**

   Initialize the assumed contents of the terminal from *filename*, which must
   have been written by `scr_dump`.  Use it when the terminal already
   displays those contents, for example after another program has drawn the
   screen, so that curses does not redraw what is already there.

   New in version 3.16

**`scr_set(filename)`**

   Use *filename*, which must have been written by `scr_dump`, as both
   the virtual screen and the assumed terminal contents.  This combines the
   effects of `scr_restore` and `scr_init`.

   New in version 3.16

### Querying the terminal

**`baudrate()`**

   Return the output speed of the terminal in bits per second.  On software
   terminal emulators it will have a fixed high value. Included for historical
   reasons; in former times, it was used to  write output loops for time delays and
   occasionally to change interfaces depending on the line speed.

**`erasechar()`**

   Return the user's current erase character as a raw byte, a `bytes`
   object of length 1.  See also `erasewchar`.

**`erasewchar()`**

   Return the user's current erase character as a one-character `str`.
   Under Unix operating systems this is a property of the controlling tty of the
   curses program, and is not set by the curses library itself.

   New in version 3.16

**`killchar()`**

   Return the user's current line kill character as a raw byte, a `bytes`
   object of length 1.  See also `killwchar`.

**`killwchar()`**

   Return the user's current line kill character as a one-character `str`.
   Under Unix operating systems this is a property of the controlling tty of the
   curses program, and is not set by the curses library itself.

   New in version 3.16

**`termname()`**

   Return the name of the terminal in use, as a bytes object.
   This is the name passed to `newterm` or
   `setupterm`, or the value of the `TERM` environment variable
   if none was given.  Some curses libraries truncate it to 14 characters.

**`longname()`**

   Return a bytes object containing the terminfo long name field describing the current
   terminal.  The maximum length of a verbose description is 128 characters.  It is
   defined only after the call to `initscr`.

**`termattrs()`**

   Return a logical OR of all video attributes supported by the terminal.  This
   information is useful when a curses program needs complete control over the
   appearance of the screen.

**`term_attrs()`**

   Like `termattrs`, but return the attributes as `WA_*` values rather than `A_*` values.

   New in version 3.16

**`has_ic()`**

   Return `True` if the terminal has insert- and delete-character capabilities.
   This function is included for historical reasons only, as all modern software
   terminal emulators have such capabilities.

**`has_il()`**

   Return `True` if the terminal has insert- and delete-line capabilities, or can
   simulate  them  using scrolling regions. This function is included for
   historical reasons only, as all modern software terminal emulators have such
   capabilities.

### Bell and screen flash

**`beep()`**

   Emit a short attention sound.

**`flash()`**

   Flash the screen.  That is, change it to reverse-video and then change it back
   in a short interval.  Some people prefer such as 'visible bell' to the audible
   attention signal produced by `beep`.

### Terminal resizing

**`resizeterm(nlines, ncols)`**

   Resize the standard and current windows to the specified dimensions, and
   adjusts other bookkeeping data used by the curses library that record the
   window dimensions (in particular the SIGWINCH handler).

**`resize_term(nlines, ncols)`**

   Backend function used by `resizeterm`, performing most of the work;
   when resizing the windows, `resize_term` blank-fills the areas that are
   extended.  The calling application should fill in these areas with
   appropriate data.  The `resize_term` function attempts to resize all
   windows.  However, due to the calling convention of pads, it is not possible
   to resize these without additional interaction with the application.

**`is_term_resized(nlines, ncols)`**

   Return `True` if `resize_term` would modify the window structure,
   `False` otherwise.

**`update_lines_cols()`**

   Update the `LINES` and `COLS` module variables.
   Useful for detecting manual screen resize.

   New in version 3.5

### Terminfo database

**`setupterm(term=None, fd=-1)`**

   Initialize the terminal.  *term* is a string giving
   the terminal name, or `None`; if omitted or `None`, the value of the
   `TERM` environment variable will be used.  *fd* is the
   file descriptor to which any initialization sequences will be sent; if not
   supplied or `-1`, the file descriptor for `sys.stdout` will be used.

   Raise a `curses.error` if the terminal could not be found or its
   terminfo database entry could not be read.  If the terminal has already
   been initialized, this function has no effect.

   **Note:**

      Calling `initscr` or `newterm` after `setupterm`
      leaks the terminal that `setupterm` allocated:
      the curses library keeps only a single current terminal
      and does not free the previously allocated one.

**`tigetflag(capname)`**

   Return the value of the Boolean capability corresponding to the terminfo
   capability name *capname* as an integer.  Return the value `-1` if *capname* is not a
   Boolean capability, or `0` if it is canceled or absent from the terminal
   description.

   `setupterm` (or `initscr`) must be called first.

**`tigetnum(capname)`**

   Return the value of the numeric capability corresponding to the terminfo
   capability name *capname* as an integer.  Return the value `-2` if *capname* is not a
   numeric capability, or `-1` if it is canceled or absent from the terminal
   description.

   `setupterm` (or `initscr`) must be called first.

**`tigetstr(capname)`**

   Return the value of the string capability corresponding to the terminfo
   capability name *capname* as a bytes object.  Return `None` if *capname*
   is not a terminfo "string capability", or is canceled or absent from the
   terminal description.

   `setupterm` (or `initscr`) must be called first.

**`tparm(str[, ...])`**

   Instantiate the bytes object *str* with the supplied parameters, where *str* should
   be a parameterized byte string obtained from the terminfo database.  For example,
   `tparm(tigetstr("cup"), 5, 3)` could result in `b'\033[6;4H'`, the exact
   result depending on terminal type.  Up to nine parameters may be supplied.
   They are integers, except in a few cases, such as `Ms` of xterm,
   where they must be bytes objects.

   `setupterm` (or `initscr`) must be called first.

   Changed in version 3.16
      Added support of bytes parameters.

**`putp(str)`**

   Equivalent to `tputs(str, 1, putchar)`; emit the value of a specified
   terminfo capability, a bytes object, for the current terminal.
   Note that the output of `putp` always goes to standard output.

   `setupterm` (or `initscr`) must be called first.

### Utilities

**`unctrl(ch)`**

   Return a bytes object which is a printable representation of the character *ch*;
   any attributes and color pair are ignored.
   Control characters are represented as a caret followed by a character,
   for example as `b'^C'`.
   Printing characters are left as they are.
   The representation of other characters is defined by the underlying curses
   library.

   *ch* must fit in a single byte; use `wunctrl` for other characters.

**`wunctrl(ch)`**

   Return a string which is a printable representation of the character *ch*;
   any attributes and color pair are ignored.
   ASCII control characters are represented as a caret followed by a character,
   for example as `'^C'`.  Printing characters, including non-ASCII characters
   printable in the locale, are left as they are.  The representation of other
   characters is defined by the underlying curses library.

   New in version 3.16

**`filter()`**

   The `.filter` routine, if used, must be called before `initscr`
   or `newterm` is called,
   and affects every screen created afterwards.
   The effect is that, during the initialization, `LINES` is set to `1`; the
   capabilities `clear`, `cup`, `cud`, `cud1`, `cuu1`, `cuu`, `vpa` are disabled; and the `home`
   string is set to the value of `cr`. The effect is that the cursor is confined to
   the current line, and so are screen updates.  This may be used for enabling
   character-at-a-time  line editing without touching the rest of the screen.

**`nofilter()`**

   Undo the effect of a previous `.filter` call.
   Like `.filter`, it must be called before `initscr` (or
   `newterm`) so that the next initialization uses the full screen
   again.

   Availability: if the underlying curses library provides `nofilter()`.

   New in version 3.16

**`use_env(flag)`**

   If used, this function should be called before `initscr` or
   `newterm` are called,
   and affects every screen created afterwards.
   When *flag* is `False`, the values of lines and columns specified in the
   terminfo database will be used, even if environment variables `LINES`
   and `COLUMNS` (used by default) are set, or if curses is running in a
   window (in which case default behavior would be to use the window size if
   `LINES` and `COLUMNS` are not set).

**`get_escdelay()`**

   Retrieves the value set by `set_escdelay`.

   New in version 3.9

**`set_escdelay(ms)`**

   Sets the number of milliseconds to wait after reading an escape character,
   to distinguish between an individual escape character entered on the
   keyboard from escape sequences sent by cursor and function keys.

   Depending on the curses library, the setting may apply to all screens,
   not only to the current one.

   New in version 3.9

**`get_tabsize()`**

   Retrieves the value set by `set_tabsize`.

   New in version 3.9

**`set_tabsize(size)`**

   Sets the number of columns used by the curses library when converting a tab
   character to spaces as it adds the tab to a window.

   Depending on the curses library, the setting may apply to all screens,
   not only to the current one, and creating a screen may reset it.

   New in version 3.9

**`napms(ms)`**

   Sleep for *ms* milliseconds.

**`delay_output(ms)`**

   Insert an *ms* millisecond pause in output.

---
Source: Python documentation, https://docs.python.org/3/library/curses.html. Licence: PSF License 2, examples 0BSD.
