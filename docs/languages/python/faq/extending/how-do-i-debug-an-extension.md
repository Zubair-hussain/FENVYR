# Extending/Embedding FAQ: How do I debug an extension?

When using GDB with dynamically loaded extensions, enable pending breakpoints
to set a breakpoint before the extension is loaded.  For example, to stop in
a function named `myfunction`:

```shell-session
$ gdb /local/bin/python
(gdb) set breakpoint pending on
(gdb) break myfunction
(gdb) run myscript.py
```

GDB resolves the breakpoint when the extension is loaded and stops when the
function is called.  You can also set a pending breakpoint directly in your
extension's source code, for example with `break myfunction.c:50`.

---
Source: Python documentation, https://docs.python.org/3/faq/extending.html. Licence: PSF License 2, examples 0BSD.
