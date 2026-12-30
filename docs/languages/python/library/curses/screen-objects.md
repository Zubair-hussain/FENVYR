# curses --- Terminal handling for character-cell displays: Screen objects

**`screen`**

   A *screen* object represents a terminal initialized by `newterm`
   (or `new_prescr`),
   in addition to the default screen created by `initscr`.
   Screen objects are returned by those functions;
   they cannot be instantiated directly.

   A screen is freed automatically once it is no longer referenced,
   either directly or through one of its windows.
   Each window keeps its screen alive,
   so a screen remains valid as long as any of its windows does.

   New in version 3.16

**`screen.close()`**

   Detach the screen's standard window,
   breaking the reference cycle between them
   so the screen can be reclaimed promptly instead of waiting for a
   garbage collection.
   Afterwards `screen.stdscr` is `None`
   and the window it returned earlier can no longer be used.
   The screen's resources are released
   once it and all its windows are no longer referenced.

   New in version 3.16

**`screen.stdscr`**

   The standard `window` of the screen,
   covering the whole terminal,
   or `None` for a screen created by `new_prescr`.

**`screen.use(func, /, *args, **kwargs)`**

   Call `func(screen, *args, **kwargs)` with the lock of the screen held,
   and return its result.
   This provides automatic protection for the screen
   against concurrent access from another thread.

   Availability: if the underlying curses library provides `use_screen()`.

   New in version 3.16

---
Source: Python documentation, https://docs.python.org/3/library/curses.html. Licence: PSF License 2, examples 0BSD.
