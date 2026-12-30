# Curses programming with Python: Displaying Text

From a C programmer's point of view, curses may sometimes look like a
twisty maze of functions, all subtly different.  For example,
`addstr` displays a string at the current cursor location in
the `stdscr` window, while `mvaddstr` moves to a given y,x
coordinate first before displaying the string. `waddstr` is just
like `addstr`, but allows specifying a window to use instead of
using `stdscr` by default. `mvwaddstr` allows specifying both
a window and a coordinate.

Fortunately the Python interface hides all these details.  `stdscr`
is a window object like any other, and methods such as
`curses.window.addstr` accept multiple argument forms.  Usually there
are four different forms.

+---------------------------------+-----------------------------------------------+
| Form                            | Description                                   |
+=================================+===============================================+
| *str* or *ch*                   | Display the string *str* or character *ch* at |
|                                 | the current position                          |
+---------------------------------+-----------------------------------------------+
| *str* or *ch*, *attr*           | Display the string *str* or character *ch*,   |
|                                 | using attribute *attr* at the current         |
|                                 | position                                      |
+---------------------------------+-----------------------------------------------+
| *y*, *x*, *str* or *ch*         | Move to position *y,x* within the window, and |
|                                 | display *str* or *ch*                         |
+---------------------------------+-----------------------------------------------+
| *y*, *x*, *str* or *ch*, *attr* | Move to position *y,x* within the window, and |
|                                 | display *str* or *ch*, using attribute *attr* |
+---------------------------------+-----------------------------------------------+

Attributes allow displaying text in highlighted forms such as boldface,
underline, reverse code, or in color.  They'll be explained in more detail in
the next subsection.

The `curses.window.addstr` method takes a Python string, bytestring
or `curses.complexstr` as the value to be displayed.  The contents
of bytestrings are sent to the terminal as-is.
On a build without wide-character support strings are encoded
using the value of the window's `window.encoding` attribute;
this defaults to the default system encoding
as returned by `locale.getencoding`.

The `curses.window.addch` methods take a character, which can be
either a string of length 1, a bytestring of length 1, an integer, or a
`curses.complexchar`.

Constants are provided for the characters of the terminal's alternate
character set.
For example, `ACS_PLMINUS` is a +/-
symbol, and `ACS_ULCORNER` is the upper left corner of a box
(handy for drawing borders).  You can also use the appropriate Unicode
character.

Windows remember where the cursor was left after the last operation, so if you
leave out the *y,x* coordinates, the string or character will be displayed
wherever the last operation left off.  You can also move the cursor with the
`move(y,x)` method.  Because some terminals always display a flashing cursor,
you may want to ensure that the cursor is positioned in some location where it
won't be distracting; it can be confusing to have the cursor blinking at some
apparently random location.

If your application doesn't need a blinking cursor at all, you can
call `curs_set(False)` to make it invisible.
The window method `curses.window.leaveok` does something different:
when its argument is true,
curses leaves the cursor wherever the last update put it,
instead of moving it back to the window's cursor position.

### Attributes and Color

Characters can be displayed in different ways.  Status lines in a text-based
application are commonly shown in reverse video, or a text viewer may need to
highlight certain words.  curses supports this by allowing you to specify an
attribute for each cell on the screen.

An attribute is an integer, each bit representing a different
attribute.  You can try to display text with multiple attribute bits
set, but curses doesn't guarantee that all the possible combinations
are available, or that they're all visually distinct.  That depends on
the ability of the terminal being used, so it's safest to stick to the
most commonly available attributes, listed here.

+----------------------+--------------------------------------+
| Attribute            | Description                          |
+======================+======================================+
| `A_BLINK`     | Blinking text                        |
+----------------------+--------------------------------------+
| `A_BOLD`      | Extra bright or bold text            |
+----------------------+--------------------------------------+
| `A_DIM`       | Half bright text                     |
+----------------------+--------------------------------------+
| `A_REVERSE`   | Reverse-video text                   |
+----------------------+--------------------------------------+
| `A_STANDOUT`  | The best highlighting mode available |
+----------------------+--------------------------------------+
| `A_UNDERLINE` | Underlined text                      |
+----------------------+--------------------------------------+

So, to display a reverse-video status line on the top line of the screen, you
could code:

```python
stdscr.addstr(0, 0, "Current mode: Typing mode",
              curses.A_REVERSE)
stdscr.refresh()
```

A `curses.complexchar` carries its attributes and color pair
together with the text of one character cell,
and a `curses.complexstr` is a run of such cells.
They are what `curses.window.in_wch` and
`curses.window.in_wchstr` return,
so a part of the screen can be read and written back
with its appearance intact.

The curses library also supports color on those terminals that provide it. The
most common such terminal is probably the Linux console, followed by color
xterms.

To use color, you must call the `curses.start_color` function soon
after calling `curses.initscr`, to initialize the default color set
(the `curses.wrapper` function does this automatically).  Once that's
done, the `curses.has_colors` function returns TRUE if the terminal
in use can
actually display color.  (Note: curses uses the American spelling 'color',
instead of the Canadian/British spelling 'colour'.  If you're used to the
British spelling, you'll have to resign yourself to misspelling it for the sake
of these functions.)

The curses library maintains a finite number of color pairs, containing a
foreground (or text) color and a background color.  You can get the attribute
value corresponding to a color pair with the `curses.color_pair`
function; this can be bitwise-OR'ed with other attributes such as
`A_REVERSE`, but again, such combinations are not guaranteed to work
on all terminals.

An example, which displays a line of text using color pair 1:

```python
stdscr.addstr("Pretty text", curses.color_pair(1))
stdscr.refresh()
```

As I said before, a color pair consists of a foreground and background color.
The `init_pair(n, f, b)` function changes the definition of color pair *n*, to
foreground color f and background color b.  Color pair 0 is hard-wired to white
on black, and cannot be changed.

Colors are numbered, and `start_color` initializes 8 basic
colors when it activates color mode.  They are: 0:black, 1:red,
2:green, 3:yellow, 4:blue, 5:magenta, 6:cyan, and 7:white.  The `curses`
module defines named constants for each of these colors:
`curses.COLOR_BLACK`, `curses.COLOR_RED`, and so forth.

Let's put all this together. To change color 1 to red text on a white
background, you would call:

```python
curses.init_pair(1, curses.COLOR_RED, curses.COLOR_WHITE)
```

When you change a color pair, any text already displayed using that color pair
will change to the new colors.  You can also display new text in this color
with:

```python
stdscr.addstr(0,0, "RED ALERT!", curses.color_pair(1))
```

Very fancy terminals can change the definitions of the actual colors to a given
RGB value.  This lets you change color 1, which is usually red, to purple or
blue or any other color you like.  Unfortunately, the Linux console doesn't
support this, so I'm unable to try it out, and can't provide any examples.  You
can check if your terminal can do this by calling
`curses.can_change_color`, which returns `True` if the capability is
there.  If you're lucky enough to have such a talented terminal, consult your
system's man pages for more information.

---
Source: Python documentation, https://docs.python.org/3/howto/curses.html. Licence: PSF License 2, examples 0BSD.
