# Curses programming with Python: Starting and ending a curses application

Before doing anything, curses must be initialized.  This is done by
calling the `curses.initscr` function, which will determine the
terminal type, send any required setup codes to the terminal, and
create various internal data structures.  If successful,
`initscr` returns a window object representing the entire
screen; this is usually called `stdscr` after the name of the
corresponding C variable.

```python
import curses
stdscr = curses.initscr()
```

Usually curses applications turn off automatic echoing of keys to the
screen, in order to be able to read keys and only display them under
certain circumstances.  This requires calling the
`curses.noecho` function.

```python
curses.noecho()
```

Applications will also commonly need to react to keys instantly,
without requiring the Enter key to be pressed; this is called cbreak
mode, as opposed to the usual buffered input mode.

```python
curses.cbreak()
```

Terminals usually return special keys, such as the cursor keys or navigation
keys such as Page Up and Home, as a multibyte escape sequence.  While you could
write your application to expect such sequences and process them accordingly,
curses can do it for you, returning a special value such as
`curses.KEY_LEFT`.  To get curses to do the job, you'll have to enable
keypad mode.

```python
stdscr.keypad(True)
```

Terminating a curses application is much easier than starting one. You'll need
to call:

```python
curses.nocbreak()
stdscr.keypad(False)
curses.echo()
```

to reverse the curses-friendly terminal settings. Then call the
`curses.endwin` function to restore the terminal to its original
operating mode.

```python
curses.endwin()
```

A common problem when debugging a curses application is to get your terminal
messed up when the application dies without restoring the terminal to its
previous state.  In Python this commonly happens when your code is buggy and
raises an uncaught exception.  Keys are no longer echoed to the screen when
you type them, for example, which makes using the shell difficult.

In Python you can avoid these complications and make debugging much easier by
importing the `curses.wrapper` function and using it like this:

```python
from curses import wrapper

def main(stdscr):
    # Clear screen
    stdscr.clear()

    # This raises ZeroDivisionError when i == 10.
    for i in range(0, 11):
        v = i-10
        stdscr.addstr(i, 0, '10 divided by {} is {}'.format(v, 10/v))

        stdscr.refresh()
        stdscr.getkey()

wrapper(main)
```

The `curses.wrapper` function takes a callable object and does the
initializations described above, also initializing colors if color
support is present.  `wrapper` then runs your provided callable.
Once the callable returns, `wrapper` will restore the original
state of the terminal.  The callable is called inside a
`try`...\ `except` that catches exceptions, restores
the state of the terminal, and then re-raises the exception.  Therefore
your terminal won't be left in a funny state on exception and you'll be
able to read the exception's message and traceback.

---
Source: Python documentation, https://docs.python.org/3/howto/curses.html. Licence: PSF License 2, examples 0BSD.
