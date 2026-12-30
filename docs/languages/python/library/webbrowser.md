# webbrowser --- Convenient web-browser controller

**`webbrowser`**

**Source code:** `Lib/webbrowser.py`

--------------

The `webbrowser` module provides a high-level interface to allow displaying
web-based documents to users. Under most circumstances, simply calling the
`.open` function from this module will do the right thing.

Under Unix, graphical browsers are preferred under X11, but text-mode browsers
will be used if graphical browsers are not available or an X11 display isn't
available.  If text-mode browsers are used, the calling process will block until
the user exits the browser.

If the environment variable `BROWSER` exists, it is interpreted as the
`os.pathsep`-separated list of browsers to try ahead of the platform
defaults.  When the value of a list part contains the string `%s`, then it is
interpreted as a literal browser command line to be used with the argument URL
substituted for `%s`; if the value is a single word that refers to one of the
already registered browsers this browser is added to the front of the search list;
if the part does not contain `%s`, it is simply interpreted as the name of the
browser to launch. [1]_

Changed in version 3.14

   The `BROWSER` variable can now also be used to reorder the list of
   platform defaults. This is particularly useful on macOS where the platform
   defaults do not refer to command-line tools on `PATH`.

For non-Unix platforms, or when a remote browser is available on Unix, the
controlling process will not wait for the user to finish with the browser, but
allow the remote browser to maintain its own windows on the display.  If remote
browsers are not available on Unix, the controlling process will launch a new
browser and wait.

On iOS, the `BROWSER` environment variable, as well as any arguments
controlling autoraise, browser preference, and new tab/window creation will be
ignored. Web pages will *always* be opened in the user's preferred browser, in
a new tab, with the browser being brought to the foreground. The use of the
`webbrowser` module on iOS requires the `ctypes` module. If
`ctypes` isn't available, calls to `.open` will fail.

---
Source: Python documentation, https://docs.python.org/3/library/webbrowser.html. Licence: PSF License 2, examples 0BSD.
