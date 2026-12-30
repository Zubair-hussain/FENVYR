# Modules: More on Modules

A module can contain executable statements as well as function definitions.
These statements initialize the module. Python executes them only the
*first* time it loads the module. [#]_
(They are also run if the file is executed as a script.)

A `lazy import` delays this execution until the first
use of the imported name. For example, in a new interpreter session:

```python
>>> lazy import fibo
>>> fibo.fib(10)  # Loads the module, then calls fib().
0 1 1 2 3 5 8
```

Lazy imports are permitted only at module scope and outside
`try`/`except`/`finally` blocks.

Each module has its own private namespace, which is used as the global namespace
by all functions defined in the module. Thus, the author of a module can
use global variables in the module without worrying about accidental clashes
with a user's global variables. On the other hand, if you know what you are
doing you can touch a module's global variables with the same notation used to
refer to its functions, `modname.itemname`.

Modules can import other modules.  It is customary but not required to place all
`import` statements at the beginning of a module (or script, for that
matter).  The imported module names, if placed at the top level of a module
(outside any functions or classes), are added to the module's global namespace.

There is a variant of the `import` statement that imports names from a
module directly into the importing module's namespace.  For example:

```python
>>> from fibo import fib, fib2
>>> fib(500)
0 1 1 2 3 5 8 13 21 34 55 89 144 233 377
```

This does not introduce the module name from which the imports are taken in the
local namespace (so in the example, `fibo` is not defined).

There is even a variant to import all names that a module defines:

```python
>>> from fibo import *
>>> fib(500)
0 1 1 2 3 5 8 13 21 34 55 89 144 233 377
```

This imports all names except those beginning with an underscore (`_`).
In most cases Python programmers do not use this facility since it introduces
an unknown set of names into the interpreter, possibly hiding some things
you have already defined.

Note that in general the practice of importing `*` from a module or package is
frowned upon, since it often causes poorly readable code. However, it is okay to
use it to save typing in interactive sessions.

If the module name is followed by `as`, then the name
following `as` is bound directly to the imported module.

```python
>>> import fibo as fib
>>> fib.fib(500)
0 1 1 2 3 5 8 13 21 34 55 89 144 233 377
```

This is effectively importing the module in the same way that `import fibo`
will do, with the only difference of it being available as `fib`.

It can also be used when utilising `from` with similar effects:

```python
>>> from fibo import fib as fibonacci
>>> fibonacci(500)
0 1 1 2 3 5 8 13 21 34 55 89 144 233 377
```

**Note:**

   For efficiency reasons, each module is only imported once per interpreter
   session.  Therefore, if you change your modules, you must restart the
   interpreter -- or, if it's just one module you want to test interactively,
   use `importlib.reload`, e.g. ``import importlib;
   importlib.reload(modulename)``.

### Executing modules as scripts

When you run a Python module with

```python
python fibo.py <arguments>
```

the code in the module will be executed, just as if you imported it, but with
the `__name__` set to `"__main__"`.  That means that by adding this code at
the end of your module:

```python
if __name__ == "__main__":
    import sys
    fib(int(sys.argv[1]))
```

you can make the file usable as a script as well as an importable module,
because the code that parses the command line only runs if the module is
executed as the "main" file:

```shell-session
$ python fibo.py 50
0 1 1 2 3 5 8 13 21 34
```

If the module is imported, the code is not run:

```python
>>> import fibo
>>>
```

This is often used either to provide a convenient user interface to a module, or
for testing purposes (running the module as a script executes a test suite).

### The Module Search Path

When a module named `spam` is imported, the interpreter first searches for
a built-in module with that name. These module names are listed in
`sys.builtin_module_names`. If not found, it then searches for a file
named `spam.py` in a list of directories given by the variable
`sys.path`.  `sys.path` is initialized from these locations:

* The directory containing the input script (or the current directory when no
  file is specified).
* `PYTHONPATH` (a list of directory names, with the same syntax as the
  shell variable `PATH`).
* The installation-dependent default (by convention including a
  `site-packages` directory, handled by the `site` module).

More details are at `sys-path-init`.

**Note:**
   On file systems which support symlinks, the directory containing the input
   script is calculated after the symlink is followed. In other words the
   directory containing the symlink is **not** added to the module search path.

After initialization, Python programs can modify `sys.path`.  The
directory containing the script being run is placed at the beginning of the
search path, ahead of the standard library path. This means that scripts in that
directory will be loaded instead of modules of the same name in the library
directory. This is an error unless the replacement is intended.  See section
`tut-standardmodules` for more information.

### "Compiled" Python files

To speed up loading modules, Python caches the compiled version of each module
in the `__pycache__` directory under the name `module.{version}.pyc`,
where the version encodes the format of the compiled file; it generally contains
the Python version number.  For example, in CPython release 3.3 the compiled
version of spam.py would be cached as `__pycache__/spam.cpython-33.pyc`.  This
naming convention allows compiled modules from different releases and different
versions of Python to coexist.

Python checks the modification date of the source against the compiled version
to see if it's out of date and needs to be recompiled.  This is a completely
automatic process.  Also, the compiled modules are platform-independent, so the
same library can be shared among systems with different architectures.

Python does not check the cache in two circumstances.  First, it always
recompiles and does not store the result for the module that's loaded directly
from the command line.  Second, it does not check the cache if there is no
source module.  To support a non-source (compiled only) distribution, the
compiled module must be in the source directory, and there must not be a source
module.

Some tips for experts:

* You can use the `-O` or `-OO` switches on the Python command
  to reduce the size of a compiled module.  The `-O` switch removes assert
  statements, the `-OO` switch removes both assert statements and __doc__
  strings.  Since some programs may rely on having these available, you should
  only use this option if you know what you're doing.  "Optimized" modules have
  an `opt-` tag and are usually smaller.  Future releases may
  change the effects of optimization.

* A program doesn't run any faster when it is read from a `.pyc`
  file than when it is read from a `.py` file; the only thing that's faster
  about `.pyc` files is the speed with which they are loaded.

* The module `compileall` can create .pyc files for all modules in a
  directory.

* There is more detail on this process, including a flow chart of the
  decisions, in `3147`.

---
Source: Python documentation, https://docs.python.org/3/tutorial/modules.html. Licence: PSF License 2, examples 0BSD.
