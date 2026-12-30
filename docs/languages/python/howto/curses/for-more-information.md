# Curses programming with Python: For More Information

This guide doesn't cover some advanced topics, such as reading the
contents of the screen or capturing mouse events from an xterm
instance, but the Python library page for the `curses` module is now
reasonably complete.  You should browse it next.

If you're in doubt about the detailed behavior of the curses
functions, consult the manual pages for your curses implementation,
whether it's ncurses or a proprietary Unix vendor's.  The manual pages
will document any quirks, and provide complete lists of all the
functions, attributes, and `ACS_\*` characters available to
you.

Because the curses API is so large, some functions aren't supported in
the Python interface.  Often this isn't because they're difficult to
implement, but because no one has needed them yet.  Also, Python
doesn't yet support the menu library associated with ncurses.
Patches adding support for these would be welcome; see
[the Python Developer's Guide](https://devguide.python.org/) to
learn more about submitting patches to Python.

* [Writing Programs with NCURSES](https://invisible-island.net/ncurses/ncurses-intro.html):
  a lengthy tutorial for C programmers.
* [The ncurses man page](https://linux.die.net/man/3/ncurses)
* [The ncurses FAQ](https://invisible-island.net/ncurses/ncurses.faq.html)
* ["Use curses... don't swear"](https://www.youtube.com/watch?v=eN1eZtjLEnU):
  video of a PyCon 2013 talk on controlling terminals using curses or Urwid.
* ["Console Applications with Urwid"](https://pyvideo.org/video/1568/console-applications-with-urwid):
  video of a PyCon CA 2012 talk demonstrating some applications written using
  Urwid.

---
Source: Python documentation, https://docs.python.org/3/howto/curses.html. Licence: PSF License 2, examples 0BSD.
