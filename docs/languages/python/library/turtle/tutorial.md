# turtle --- Turtle graphics: Tutorial

New users should start here. In this tutorial we'll explore some of the
basics of turtle drawing.

### Starting a turtle environment

In a Python shell, import all the objects of the `turtle` module:

```python
from turtle import *
```

If you run into a `Standard library module '_tkinter' was not found` error,
you'll have to install the `Tk interface package` on your system.

Nothing appears yet. To open the turtle window, make the turtle visible:

```python
showturtle()
```

A new window opens, with the turtle in the middle, shown as an arrow
heading East.

### Basic drawing

Send the turtle forward 100 steps:

```python
forward(100)
```

You should see a line drawn by the turtle, heading East. Change the
direction of the turtle, so that it turns 120 degrees left
(anti-clockwise):

```python
left(120)
```

Let's continue by drawing a triangle:

```python
forward(100)
left(120)
forward(100)
```

Notice how the turtle, represented by an arrow, points in different
directions as you steer it.

Experiment with those commands, and also with `backward()` and
`right()`. Many commands also have shorter aliases, such as `fd()` for
`forward`.

#### Pen control

Try changing the color - for example, `color('blue')` - and
width of the line - for example, `width(3)` - and then drawing again.

You can also move the turtle around without drawing, by lifting up the pen:
`up()` before moving. To start drawing again, use `down()`.

#### The turtle's position

Send your turtle back to its starting-point (useful if it has disappeared
off-screen):

```python
home()
```

The home position is at the center of the turtle's screen. If you ever need to
know them, get the turtle's x-y coordinates with:

```python
pos()
```

Home is at `(0, 0)`.

And after a while, it will probably help to clear the window so we can start
anew:

```python
clearscreen()
```

### Making algorithmic patterns

Using loops, it's possible to build up geometric patterns:

```python
for steps in range(100):
    for c in ('blue', 'red', 'green'):
        color(c)
        forward(steps)
        right(30)
```

\ - which of course, are limited only by the imagination!

Let's draw the star shape at the top of this page. We want red lines,
filled in with yellow:

```python
color('red')
fillcolor('yellow')
```

Just as `up()` and `down()` determine whether lines will be drawn,
filling can be turned on and off:

```python
begin_fill()
```

Next we'll create a loop:

```python
start = pos()

while True:
    forward(200)
    left(170)
    if distance(start) < 1:
        break
```

`distance(start) < 1` is a good way to know when the turtle is back at its
start position.

Finally, complete the filling:

```python
end_fill()
```

(Note that filling only actually takes place when you give the
`end_fill()` command.)

---
Source: Python documentation, https://docs.python.org/3/library/turtle.html. Licence: PSF License 2, examples 0BSD.
