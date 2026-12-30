# Remote debugging attachment protocol: Disabling remote debugging

To disable remote debugging support, use any of the following:

* Set the `PYTHON_DISABLE_REMOTE_DEBUG` environment variable to `1` before
  starting the interpreter.
* Use the `-X disable-remote-debug` command-line option.
* Compile Python with the `--without-remote-debug` build flag.

---
Source: Python documentation, https://docs.python.org/3/howto/remote_debugging.html. Licence: PSF License 2, examples 0BSD.
