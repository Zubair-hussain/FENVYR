# Library and Extension FAQ: Common tasks

### How do I test a Python program or component?

Python comes with two testing frameworks.  The `doctest` module finds
examples in the docstrings for a module and runs them, comparing the output with
the expected output given in the docstring.

The `unittest` module is a fancier testing framework modelled on Java and
Smalltalk testing frameworks.

To make testing easier, you should use good modular design in your program.
Your program should have almost all functionality
encapsulated in either functions or class methods -- and this sometimes has the
surprising and delightful effect of making the program run faster (because local
variable accesses are faster than global accesses).  Furthermore the program
should avoid depending on mutating global variables, since this makes testing
much more difficult to do.

The "global main logic" of your program may be as simple as

```python
if __name__ == "__main__":
    main_logic()
```

at the bottom of the main module of your program.

Once your program is organized as a tractable collection of function and class
behaviours, you should write test functions that exercise the behaviours.  A
test suite that automates a sequence of tests can be associated with each module.
This sounds like a lot of work, but since Python is so terse and flexible it's
surprisingly easy.  You can make coding much more pleasant and fun by writing
your test functions in parallel with the "production code", since this makes it
easy to find bugs and even design flaws earlier.

"Support modules" that are not intended to be the main module of a program may
include a self-test of the module.

```python
if __name__ == "__main__":
    self_test()
```

Even programs that interact with complex external interfaces may be tested when
the external interfaces are unavailable by using "fake" interfaces implemented
in Python.

### How do I create documentation from doc strings?

The `pydoc` module can create HTML from the doc strings in your Python
source code.  An alternative for creating API documentation purely from
docstrings is [epydoc](https://epydoc.sourceforge.net/).  [Sphinx](https://www.sphinx-doc.org) can also include docstring content.

### How do I get a single keypress at a time?

For Unix variants there are several solutions.  It's straightforward to do this
using curses, but curses is a fairly large module to learn.

   Here's a solution without curses:
   import termios, fcntl, sys, os
   fd = sys.stdin.fileno()

   oldterm = termios.tcgetattr(fd)
   newattr = termios.tcgetattr(fd)
   newattr[3] = newattr[3] & ~termios.ICANON & ~termios.ECHO
   termios.tcsetattr(fd, termios.TCSANOW, newattr)

   oldflags = fcntl.fcntl(fd, fcntl.F_GETFL)
   fcntl.fcntl(fd, fcntl.F_SETFL, oldflags | os.O_NONBLOCK)

   try:
       while True:
           try:
               c = sys.stdin.read(1)
               print("Got character", repr(c))
           except OSError:
               pass
   finally:
       termios.tcsetattr(fd, termios.TCSAFLUSH, oldterm)
       fcntl.fcntl(fd, fcntl.F_SETFL, oldflags)

   You need the `termios` and the `fcntl` module for any of this to
   work, and I've only tried it on Linux, though it should work elsewhere.  In
   this code, characters are read and printed one at a time.

   `termios.tcsetattr` turns off stdin's echoing and disables canonical
   mode.  `fcntl.fnctl` is used to obtain stdin's file descriptor flags
   and modify them for non-blocking mode.  Since reading stdin when it is empty
   results in an `OSError`, this error is caught and ignored.

   Changed in version 3.3
      *sys.stdin.read* used to raise `IOError`. Starting from Python 3.3
      `IOError` is alias for `OSError`.

---
Source: Python documentation, https://docs.python.org/3/faq/library.html. Licence: PSF License 2, examples 0BSD.
