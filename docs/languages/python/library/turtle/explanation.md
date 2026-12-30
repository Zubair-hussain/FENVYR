# turtle --- Turtle graphics: Explanation

A turtle object draws on a screen object, and there are a number of key classes in
the turtle object-oriented interface that can be used to create them and relate
them to each other.

A `Turtle` instance will automatically create a `Screen`
instance if one is not already present.

`Turtle` is a subclass of `RawTurtle`, which *doesn't* automatically
create a drawing surface - a *canvas* will need to be provided or created for
it. The *canvas* can be a `tkinter.Canvas`, `ScrolledCanvas`
or `TurtleScreen`.

`TurtleScreen` is the basic drawing surface for a
turtle. `Screen` is a subclass of `TurtleScreen`, and
includes `some additional methods` for managing its
appearance (including size and title) and behaviour. `TurtleScreen`'s
constructor needs a `tkinter.Canvas` or a
`ScrolledCanvas` as an argument.

The functional interface for turtle graphics uses the various methods of
`Turtle` and `TurtleScreen`/`Screen`. Behind the scenes, a screen
object is automatically created whenever a function derived from a `Screen`
method is called. Similarly, a turtle object is automatically created
whenever any of the functions derived from a Turtle method is called.

To use multiple turtles on a screen, the object-oriented interface must be
used.

---
Source: Python documentation, https://docs.python.org/3/library/turtle.html. Licence: PSF License 2, examples 0BSD.
