# tkinter.ttk --- Tk themed widgets: Ttk widgets

Ttk comes with 18 widgets, twelve of which already existed in tkinter:
`Button`, `Checkbutton`, `Entry`, `Frame`,
`Label`, `LabelFrame`, `Menubutton`, `PanedWindow`,
`Radiobutton`, `Scale`, `Scrollbar`, and `Spinbox`.
The other six are new: `Combobox`, `Notebook`,
`Progressbar`, `Separator`, `Sizegrip` and
`Treeview`. All of them are subclasses of `Widget`.

Using the Ttk widgets gives the application an improved look and feel.
As discussed above, there are differences in how the styling is coded.

Tk code:

```python
l1 = tkinter.Label(text="Test", fg="black", bg="white")
l2 = tkinter.Label(text="Test", fg="black", bg="white")
```

Ttk code:

```python
style = ttk.Style()
style.configure("BW.TLabel", foreground="black", background="white")

l1 = ttk.Label(text="Test", style="BW.TLabel")
l2 = ttk.Label(text="Test", style="BW.TLabel")
```

For more information about TtkStyling_, see the `Style` class
documentation.

---
Source: Python documentation, https://docs.python.org/3/library/tkinter.ttk.html. Licence: PSF License 2, examples 0BSD.
