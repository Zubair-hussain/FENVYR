# tkinter.ttk --- Tk themed widgets: Using Ttk

To start using Ttk, import its module:

```python
from tkinter import ttk
```

To override the basic Tk widgets, the import should follow the Tk import:

```python
from tkinter import *
from tkinter.ttk import *
```

That code causes several `tkinter.ttk` widgets (`Button`,
`Checkbutton`, `Entry`, `Frame`, `Label`,
`LabelFrame`, `Menubutton`, `OptionMenu`,
`PanedWindow`, `Radiobutton`, `Scale`,
`Scrollbar` and `Spinbox`) to
automatically replace the Tk widgets.

**Note:**

   Overriding the classic widgets with `from tkinter.ttk import *`
   is convenient for adapting existing code,
   but new code is usually clearer if it imports the module
   as `from tkinter import ttk` and refers to the themed widgets explicitly,
   such as `ttk.Button`.

This has the direct benefit of using the new widgets which gives a better look
and feel across platforms; however, the replacement widgets are not completely
compatible.
The main difference is that widget options such as `fg`, `bg` and others
related to widget styling are no longer present in Ttk widgets.
Instead, use the `ttk.Style` class for improved styling effects.

---
Source: Python documentation, https://docs.python.org/3/library/tkinter.ttk.html. Licence: PSF License 2, examples 0BSD.
