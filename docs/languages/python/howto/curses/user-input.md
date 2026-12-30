# Curses programming with Python: User Input

The C curses library offers only very simple input mechanisms. Python's
`curses` module adds a basic text-input widget.  (Other libraries
such as `Urwid` have more extensive collections of widgets.)

There are three methods for getting input from a window:

* `curses.window.get_wch` refreshes the screen and then waits for
  the user to hit a key, displaying the key if `curses.echo` has been
  called earlier.  You can optionally specify a coordinate to which
  the cursor should be moved before pausing.

* `curses.window.getch` does the same thing but returns the code of
  the key instead of a character.
  With ncurses this is a single byte of the key's encoding in the current
  locale, so a character encoded with several bytes takes several calls,
  one byte per call.

* `curses.window.getkey` does the same as `getch` but returns
  a string:
  an ordinary key as a 1-character string,
  and a special key as its name, such as `KEY_UP`.

It's possible to not wait for the user using the
`curses.window.nodelay` window method. After `nodelay(True)`,
the reads for the window become non-blocking.
To signal that no input is ready,
`get_wch` and `getkey` raise an exception,
and `getch` returns `-1`.
There's also a `curses.halfdelay` function, which can be used to (in
effect) set a timer on each read; if no input becomes
available within a specified delay (measured in tenths of a second),
the read fails the same way.

Special keys such as Page Up, Home, or the cursor keys are returned by all
three as one of the `KEY_* constants`,
all larger than 255.
You can compare the value returned to constants such as
`curses.KEY_PPAGE`,
`curses.KEY_HOME`, or `curses.KEY_LEFT`.  The main loop of
your program may look something like this:

```python
while True:
    c = stdscr.get_wch()
    if c == 'p':
        PrintDocument()
    elif c == 'q':
        break  # Exit the while loop
    elif c == curses.KEY_HOME:
        x = y = 0
```

The `curses.ascii` module supplies ASCII class membership functions that
take either integer or 1-character string arguments; these may be useful in
writing more readable tests for such loops.  It also supplies
conversion functions  that take either integer or 1-character-string arguments
and return the same type.  For example, `curses.ascii.ctrl` returns the
control character corresponding to its argument.

There's also a method to retrieve an entire line,
`curses.window.get_wstr`.  It isn't used very often, because its
functionality is quite limited; the only editing keys available are
the erase and kill characters, and the Enter key, which terminates the line.
It can optionally be limited to a fixed number of characters;
`curses.window.getstr` returns a bytes object instead.

```python
curses.echo()            # Enable echoing of characters

# Get a line of at most 15 characters, with the cursor on the top line
s = stdscr.get_wstr(0,0, 15)
```

The `curses.textpad` module supplies a text box that supports an
Emacs-like set of keybindings.  Various methods of the
`curses.textpad.Textbox` class support editing with input
validation and gathering the edit results either with or without
trailing spaces.  Here's an example:

```python
import curses
from curses.textpad import Textbox, rectangle

def main(stdscr):
    stdscr.addstr(0, 0, "Enter IM message: (hit Ctrl-G to send)")

    editwin = curses.newwin(5,30, 2,1)
    rectangle(stdscr, 1,0, 1+5+1, 1+30+1)
    stdscr.refresh()

    box = Textbox(editwin)

    # Let the user edit until Ctrl-G is struck.
    box.edit()

    # Get resulting contents
    message = box.gather()
```

See the library documentation on `curses.textpad` for more details.

---
Source: Python documentation, https://docs.python.org/3/howto/curses.html. Licence: PSF License 2, examples 0BSD.
