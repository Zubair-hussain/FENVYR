# pdb --- The Python Debugger

**`pdb`**

**Source code:** `Lib/pdb.py`

--------------

The module `pdb` defines an interactive source code debugger for Python
programs.  It supports setting (conditional) breakpoints and single stepping at
the source line level, inspection of stack frames, source code listing, and
evaluation of arbitrary Python code in the context of any stack frame.  It also
supports post-mortem debugging and can be called under program control.

The debugger is extensible -- it is actually defined as the class `Pdb`.
This is currently undocumented but easily understood by reading the source.  The
extension interface uses the modules `bdb` and `cmd`.

**See also:**

   Module `faulthandler`
      Used to dump Python tracebacks explicitly, on a fault, after a timeout,
      or on a user signal.

   Module `traceback`
      Standard interface to extract, format and print stack traces of Python programs.

The typical usage to break into the debugger is to insert:

```python
import pdb; pdb.set_trace()
```

Or:

```python
breakpoint()
```

at the location you want to break into the debugger, and then run the program.
You can then step through the code following this statement, and continue
running without the debugger using the `continue` command.

Changed in version 3.7
   The built-in `breakpoint`, when called with defaults, can be used
   instead of `import pdb; pdb.set_trace()`.

```python
def double(x):
   breakpoint()
   return x * 2
val = 3
print(f"{val} * 2 is {double(val)}")
```

The debugger's prompt is `(Pdb)`, which is the indicator that you are in debug mode:

```python
> ...(2)double()
-> breakpoint()
(Pdb) p x
3
(Pdb) continue
3 * 2 is 6
```

Changed in version 3.3
   Tab-completion via the `readline` module is available for commands and
   command arguments, e.g. the current global and local names are offered as
   arguments of the `p` command.

---
Source: Python documentation, https://docs.python.org/3/library/pdb.html. Licence: PSF License 2, examples 0BSD.
