# __main__ --- Top-level code environment: import __main__

Regardless of which module a Python program was started with, other modules
running within that same program can import the top-level environment's scope
(`namespace`) by importing the `__main__` module.  This doesn't import
a `__main__.py` file but rather whichever module that received the special
name `'__main__'`.

Here is an example module that consumes the `__main__` namespace:

```python
# namely.py

import __main__

def did_user_define_their_name():
    return 'my_name' in dir(__main__)

def print_user_name():
    if not did_user_define_their_name():
        raise ValueError('Define the variable `my_name`!')

    print(__main__.my_name)
```

Example usage of this module could be as follows:

```python
# start.py

import sys

from namely import print_user_name

# my_name = "Dinsdale"

def main():
    try:
        print_user_name()
    except ValueError as ve:
        return str(ve)

if __name__ == "__main__":
    sys.exit(main())
```

Now, if we started our program, the result would look like this:

```shell-session
$ python start.py
Define the variable `my_name`!
```

The exit code of the program would be 1, indicating an error. Uncommenting the
line with `my_name = "Dinsdale"` fixes the program and now it exits with
status code 0, indicating success:

```shell-session
$ python start.py
Dinsdale
```

Note that importing `__main__` doesn't cause any issues with unintentionally
running top-level code meant for script use which is put in the
`if __name__ == "__main__"` block of the `start` module. Why does this work?

Python inserts an empty `__main__` module in `sys.modules` at
interpreter startup, and populates it by running top-level code. In our example
this is the `start` module which runs line by line and imports `namely`.
In turn, `namely` imports `__main__` (which is really `start`). That's an
import cycle! Fortunately, since the partially populated `__main__`
module is present in `sys.modules`, Python passes that to `namely`.
See `Special considerations for __main__` in the
import system's reference for details on how this works.

The Python REPL is another example of a "top-level environment", so anything
defined in the REPL becomes part of the `__main__` scope:

```python
>>> import namely
>>> namely.did_user_define_their_name()
False
>>> namely.print_user_name()
Traceback (most recent call last):
...
ValueError: Define the variable `my_name`!
>>> my_name = 'Jabberwocky'
>>> namely.did_user_define_their_name()
True
>>> namely.print_user_name()
Jabberwocky
```

The `__main__` scope is used in the implementation of `pdb` and
`rlcompleter`.

---
Source: Python documentation, https://docs.python.org/3/library/__main__.html. Licence: PSF License 2, examples 0BSD.
