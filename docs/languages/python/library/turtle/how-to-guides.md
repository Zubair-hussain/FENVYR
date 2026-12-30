# turtle --- Turtle graphics: How-to guides

This section covers some typical turtle use-cases and approaches.

### How to automatically begin and end filling

Starting with Python 3.14, you can use the `fill` `context manager`
instead of `begin_fill` and `end_fill` to automatically begin and
end fill. Here is an example:

```python
with fill():
    for i in range(4):
        forward(100)
        right(90)

forward(200)
```

The code above is equivalent to:

```python
begin_fill()
for i in range(4):
    forward(100)
    right(90)
end_fill()

forward(200)
```

### How to use compound shapes

To use compound turtle shapes, which consist of several polygons of different
color, you must use the helper class `Shape` explicitly as described
below:

1. Create an empty `Shape` object of type "compound".
2. Add as many components to this object as desired, using the
   `Shape.addcomponent` method.

   For example:

```python
>>> s = Shape("compound")
>>> poly1 = ((0,0), (10,-5), (0,10), (-10,-5))
>>> s.addcomponent(poly1, "red", "blue")
>>> poly2 = ((0,0), (10,-5), (-10,-5))
>>> s.addcomponent(poly2, "blue", "red")
```

3. Now add the Shape to the Screen's shape list and use it:

```python
>>> register_shape("myshape", s)
>>> shape("myshape")
```

### How to use the `turtle` module namespace

Using `from turtle import *` is convenient - but be warned that it imports a
rather large collection of objects, and if you're doing anything but turtle
graphics you run the risk of a name conflict (this becomes even more an issue
if you're using turtle graphics in a script where other modules might be
imported).

The solution is to use `import turtle` - `fd()` becomes
`turtle.fd()`, `width()` becomes `turtle.width()` and so on. (If typing
"turtle" over and over again becomes tedious, use for example ``import turtle
as t`` instead.)

### How to use turtle graphics in a script

It's recommended to use the `turtle` module namespace as described
immediately above, for example:

```python
import turtle as t
from random import random

for i in range(100):
    steps = int(random() * 100)
    angle = int(random() * 360)
    t.right(angle)
    t.fd(steps)
```

Another step is also required though - as soon as the script ends, Python
will also close the turtle's window. Add:

```python
t.mainloop()
```

to the end of the script. The script will now wait to be dismissed and
will not exit until it is terminated, for example by closing the turtle
graphics window.

### How to use object-oriented turtle graphics

**See also:** `Explanation of the object-oriented interface`

Other than for very basic introductory purposes, or for trying things out
as quickly as possible, it's more usual and much more powerful to use the
object-oriented approach to turtle graphics. For example, this allows
multiple turtles on screen at once.

In this approach, the various turtle commands are methods of objects (mostly of
`Turtle` objects). You *can* use the object-oriented approach in the shell,
but it would be more typical in a Python script.

The example above then becomes:

```python
from turtle import Turtle
from random import random

t = Turtle()
for i in range(100):
    steps = int(random() * 100)
    angle = int(random() * 360)
    t.right(angle)
    t.fd(steps)

t.screen.mainloop()
```

Note the last line. `t.screen` is an instance of the `Screen`
that a Turtle instance exists on; it's created automatically along with
the turtle.

The turtle's screen can be customised, for example:

```python
t.screen.title('Object-oriented turtle demo')
t.screen.bgcolor("orange")
```

### How to use `help`

The public methods of the Screen and Turtle classes are documented extensively
via docstrings.  So these can be used as online-help via the Python help
facilities:

- When using IDLE, tooltips show the signatures and first lines of the
  docstrings of typed in function/method calls.

- Calling `help` on methods or functions displays the docstrings:

```python
>>> help(TurtleScreen.bgcolor)
Help on function bgcolor in module turtle:

bgcolor(self, *args)
    Return or set the background color of the TurtleScreen.

    Four input formats are allowed:
      - bgcolor()
        Return the current background color as a color specification
        string or as a tuple (see example).  May be used as input
        to another color(), pencolor(), fillcolor() or bgcolor() call.
      - bgcolor(colorstring)
        Set the background color to colorstring, which is a Tk color
        specification string, such as "red", "yellow", or "#33cc8c".
      - bgcolor((r, g, b))
        Set the background color to the RGB color represented by
        the tuple of r, g, and b.  Each of r, g, and b must be
        between 0 and colormode, where colormode is either 1.0 or 255
        (see colormode()).
      - bgcolor(r, g, b)
        Set the background color to the RGB color represented by
        r, g, and b.  Each of r, g, and b must be between 0 and
        colormode.

    Example (for a TurtleScreen instance named screen):
        >>> screen.bgcolor("orange")
        >>> screen.bgcolor()
        'orange'
        >>> screen.colormode(255)
        >>> screen.bgcolor("#800080")
        >>> screen.bgcolor()
        (128.0, 0.0, 128.0)

>>> help(Turtle.penup)
Help on function penup in module turtle:

penup(self)
    Lift the pen.

    Aliases: penup | pu | up

    The turtle does not draw when it moves.
```

- The docstrings of the functions which are derived from methods have a modified
  form:

```python
>>> help(bgcolor)
Help on function bgcolor in module turtle:

bgcolor(*args)
    Return or set the background color of the TurtleScreen.

    Four input formats are allowed:
      - bgcolor()
        Return the current background color as a color specification
        string or as a tuple (see example).  May be used as input
        to another color(), pencolor(), fillcolor() or bgcolor() call.
      - bgcolor(colorstring)
        Set the background color to colorstring, which is a Tk color
        specification string, such as "red", "yellow", or "#33cc8c".
      - bgcolor((r, g, b))
        Set the background color to the RGB color represented by
        the tuple of r, g, and b.  Each of r, g, and b must be
        between 0 and colormode, where colormode is either 1.0 or 255
        (see colormode()).
      - bgcolor(r, g, b)
        Set the background color to the RGB color represented by
        r, g, and b.  Each of r, g, and b must be between 0 and
        colormode.

    Example:
        >>> bgcolor("orange")
        >>> bgcolor()
        'orange'
        >>> colormode(255)
        >>> bgcolor("#800080")
        >>> bgcolor()
        (128.0, 0.0, 128.0)

>>> help(penup)
Help on function penup in module turtle:

penup()
    Lift the pen.

    Aliases: penup | pu | up

    The turtle does not draw when it moves.
```

These modified docstrings are created automatically together with the function
definitions that are derived from the methods at import time.

### Translation of docstrings into different languages

The docstrings of the public methods of the Screen and Turtle classes, and of
the corresponding functions, can be replaced with translations, so that
`help` and IDE tooltips are shown in another language. However, only the help
text is translated, the names of the functions and methods stay the same.

Translations are distributed on PyPI in the `turtle-translations`
package. To use them, install the package with `pip` and select the
language with the `PYTHON_TURTLE_LANG` environment variable. For
example, to show the help text in Spanish:

```console
$ python -m pip install turtle-translations
$ PYTHON_TURTLE_LANG=es python
>>> import turtle
>>> help(turtle.forward)
```

The language can also be set permanently with the *language* entry of the
`turtle.cfg` file (see `turtle-configuration`). If no translation
is found for the selected language, the English docstrings are kept.

To add a new language or improve an existing translation, see the
contribution instructions in the `turtle-translations` project.

A translation is a docstring dictionary. It is a top-level module named
`turtle_docstringdict_{language}.py` on `sys.path` defining a
dictionary named `docsdict`, the keys of which are method names such as
`Turtle.forward` and the values of which are the translated docstrings. It is
read in at import time. Entries naming a method which does not exist in the
running version are ignored.

Changed in version 3.16
   Entries naming an unknown method are ignored instead of reported.

**`PYTHON_TURTLE_LANG`**

   The name of the language to read the translation for. It takes precedence
   over the *language* entry of the `turtle.cfg` file.

   New in version 3.16

**`write_docstringdict(filename="turtle_docstringdict")`**

   :param filename: a string

   Write the docstring dictionary to a Python script. The dictionary is written
   to the file `{filename}.py`. It is intended to serve as a template for
   translating the docstrings into different languages. This function has to
   be called explicitly. It is not used by the turtle graphics classes.

### How to configure Screen and Turtles

The built-in default configuration mimics the appearance and behaviour of the
old turtle module in order to retain best possible compatibility with it.

If you want to use a different configuration which better reflects the features
of this module or which better fits to your needs, for example for use in a
classroom, you can prepare a configuration file `turtle.cfg` which will be
read at import time and modify the configuration according to its settings.

The built-in configuration would correspond to the following `turtle.cfg`:

```ini
width = 0.5
height = 0.75
leftright = None
topbottom = None
canvwidth = 400
canvheight = 300
mode = standard
colormode = 1.0
delay = 10
undobuffersize = 1000
shape = classic
pencolor = black
fillcolor = black
resizemode = noresize
visible = True
language = english
exampleturtle = turtle
examplescreen = screen
title = Python Turtle Graphics
using_IDLE = False
```

Short explanation of selected entries:

- The first four lines correspond to the arguments of the `Screen.setup`
  method.
- Line 5 and 6 correspond to the arguments of the method
  `Screen.screensize`.
- *shape* can be any of the built-in shapes, such as arrow or turtle. For more
  information, see `shape`.
- If you want to use no fill color (that is, make the turtle transparent), you
  have to write `fillcolor = ""` (but all nonempty strings must not have
  quotes in the cfg file).
- If you want the turtle's appearance to reflect its state, you have to set
  `resizemode = auto`.
- The *language* entry selects the language of the docstrings, unless the
  `PYTHON_TURTLE_LANG` environment variable is set. See
  `turtle-docstring-translation` for more information.
- The entries *exampleturtle* and *examplescreen* define the names of these
  objects as they occur in the docstrings.  The transformation of
  method-docstrings to function-docstrings will delete these names from the
  docstrings.
- *using_IDLE*: Set this to `True` if you regularly work with IDLE and its `-n`
  switch ("no subprocess").  This will prevent `exitonclick` from
  entering the mainloop.

There can be a `turtle.cfg` file in the directory where `turtle` is
stored and an additional one in the current working directory.  The latter will
override the settings of the first one.

The `Lib/turtledemo` directory contains a `turtle.cfg` file.  You can
study it as an example and see its effects when running the demos (preferably
not from within the demo-viewer).

---
Source: Python documentation, https://docs.python.org/3/library/turtle.html. Licence: PSF License 2, examples 0BSD.
