# turtle --- Turtle graphics: Reference

### Turtle methods and functions

Most of the examples in this section refer to a Turtle instance called
`turtle`.

#### Move and draw

**`forward(distance)`**

              fd(distance)

   :param distance: a number

   Move the turtle forward by the specified *distance*, in the direction the
   turtle is headed.

```python
>>> turtle.position()
(0.00,0.00)
>>> turtle.forward(25)
>>> turtle.position()
(25.00,0.00)
>>> turtle.forward(-75)
>>> turtle.position()
(-50.00,0.00)
```

**`back(distance)`**

              bk(distance)
              backward(distance)

   :param distance: a number

   Move the turtle backward by *distance*, opposite to the direction the
   turtle is headed. The turtle's heading does not change.

```python
>>> turtle.goto(0, 0)
```

```python
>>> turtle.position()
(0.00,0.00)
>>> turtle.backward(30)
>>> turtle.position()
(-30.00,0.00)
```

**`right(angle)`**

              rt(angle)

   :param angle: a number

   Turn the turtle right by the specified *angle*. The angle is measured in
   degrees by default; the unit can be changed with `degrees` or
   `radians`. How the heading is measured depends on the turtle mode,
   see `mode`.

```python
>>> turtle.setheading(22)
```

```python
>>> turtle.heading()
22.0
>>> turtle.right(45)
>>> turtle.heading()
337.0
```

**`left(angle)`**

              lt(angle)

   :param angle: a number

   Turn the turtle left by the specified *angle*. The angle is measured in
   degrees by default; the unit can be changed with `degrees` or
   `radians`. How the heading is measured depends on the turtle mode,
   see `mode`.

```python
>>> turtle.setheading(22)
```

```python
>>> turtle.heading()
22.0
>>> turtle.left(45)
>>> turtle.heading()
67.0
```

**`goto(x, y=None)`**

              setpos(x, y=None)
              setposition(x, y=None)

   :param x: a number or a pair/vector of numbers
   :param y: a number or `None`

   Move the turtle to an absolute position. If *y* is `None`, *x* must be a
   pair of coordinates or a `Vec2D`, for example as returned by
   `pos`. If the pen is down, a line is drawn. The turtle's heading does
   not change.

```python
>>> turtle.goto(0, 0)
```

```python
>>> tp = turtle.pos()
>>> tp
(0.00,0.00)
>>> turtle.goto(60,30)
>>> turtle.pos()
(60.00,30.00)
>>> turtle.goto((20,80))
>>> turtle.pos()
(20.00,80.00)
>>> turtle.goto(tp)
>>> turtle.pos()
(0.00,0.00)
```

**`teleport(x=None, y=None, *, fill_gap=False)`**

   :param x: a number or `None`
   :param y: a number or `None`
   :param fill_gap: a boolean

   Teleport, or instantly move, the turtle to an absolute position. Unlike
   `goto`, no line is drawn. If *x* or *y* is not given, that coordinate
   is kept as it is. The turtle's heading does not change.

   If the turtle is filling a shape, the shape drawn so far is finished and
   filled before teleporting, and filling starts again at the new position.
   Pass `fill_gap=True` to keep filling one shape instead. The teleport then
   counts as an edge of the shape, as it would with `goto`.

```python
>>> turtle.goto(0, 0)
```

```python
>>> tp = turtle.pos()
>>> tp
(0.00,0.00)
>>> turtle.teleport(60)
>>> turtle.pos()
(60.00,0.00)
>>> turtle.teleport(y=10)
>>> turtle.pos()
(60.00,10.00)
>>> turtle.teleport(20, 30)
>>> turtle.pos()
(20.00,30.00)
```

   New in version 3.12

**`setx(x)`**

   :param x: a number

   Set the turtle's x coordinate to *x*. The y coordinate is unchanged.

```python
>>> turtle.goto(0, 240)
```

```python
>>> turtle.position()
(0.00,240.00)
>>> turtle.setx(10)
>>> turtle.position()
(10.00,240.00)
```

**`sety(y)`**

   :param y: a number

   Set the turtle's y coordinate to *y*. The x coordinate is unchanged.

```python
>>> turtle.goto(0, 40)
```

```python
>>> turtle.position()
(0.00,40.00)
>>> turtle.sety(-10)
>>> turtle.position()
(0.00,-10.00)
```

**`setheading(to_angle)`**

              seth(to_angle)

   :param to_angle: a number

   Set the turtle's heading to *to_angle*. Here are some common directions in
   degrees:

   =================== ====================
    standard mode           logo mode
   =================== ====================
      0 - east                0 - north
     90 - north              90 - east
    180 - west              180 - south
    270 - south             270 - west
   =================== ====================

```python
>>> turtle.setheading(90)
>>> turtle.heading()
90.0
```

**`home()`**

   Move the turtle to the origin, coordinates (0,0). The turtle's heading is
   set to its start orientation, which depends on the turtle mode, see
   `mode`.

```python
>>> turtle.setheading(90)
>>> turtle.goto(0, -10)
```

```python
>>> turtle.heading()
90.0
>>> turtle.position()
(0.00,-10.00)
>>> turtle.home()
>>> turtle.position()
(0.00,0.00)
>>> turtle.heading()
0.0
```

**`circle(radius, extent=None, steps=None)`**

   :param radius: a number
   :param extent: a number or `None`
   :param steps: an integer or `None`

   Draw a circle with the given *radius*. The center is *radius* units left
   of the turtle; *extent*, an angle, determines which part of the circle is
   drawn. If *extent* is not given, draw the entire circle. If *extent* is
   not a full circle, one endpoint of the arc is the current pen position.
   Draw the arc in the counterclockwise direction if *radius* is positive,
   otherwise in the clockwise direction. Finally, the turtle's heading is
   changed by *extent*.

   As the circle is approximated by an inscribed regular polygon, *steps*
   determines the number of steps to use. If not given, it will be calculated
   automatically. May be used to draw regular polygons.

```python
>>> turtle.home()
>>> turtle.position()
(0.00,0.00)
>>> turtle.heading()
0.0
>>> turtle.circle(50)
>>> turtle.position()
(-0.00,0.00)
>>> turtle.heading()
0.0
>>> turtle.circle(120, 180)  # draw a semicircle
>>> turtle.position()
(0.00,240.00)
>>> turtle.heading()
180.0
```

**`dot()`**

              dot(size)
              dot(color, /)
              dot(size, color, /)
              dot(size, r, g, b, /)

   :param size: a positive integer or `None`
   :param color: a colorstring or a numeric color tuple

   Draw a circular dot with diameter *size*, using *color*. If *size* is not
   given, the larger of `pensize + 4` and `2 * pensize` is used. If
   *color* is not given, the current pencolor is used.

```python
>>> turtle.home()
>>> turtle.dot()
>>> turtle.fd(50); turtle.dot(20, "blue"); turtle.fd(50)
>>> turtle.position()
(100.00,-0.00)
>>> turtle.heading()
0.0
```

**`stamp()`**

   Stamp a copy of the turtle shape onto the canvas and return its id. The
   stamp is placed at the current turtle position. The returned id can be
   used to delete the stamp with `clearstamp`.

```python
>>> turtle.color("blue")
>>> stamp_id = turtle.stamp()
>>> turtle.fd(50)
```

**`clearstamp(stampid)`**

   :param stampid: an integer

   Delete the stamp with the given *stampid*. *stampid* must be the return
   value of a previous `stamp` call.

```python
>>> turtle.position()
(150.00,-0.00)
>>> turtle.color("blue")
>>> astamp = turtle.stamp()
>>> turtle.fd(50)
>>> turtle.position()
(200.00,-0.00)
>>> turtle.clearstamp(astamp)
>>> turtle.position()
(200.00,-0.00)
```

**`clearstamps(n=None)`**

   :param n: an integer or `None`

   Delete all or the first or last *n* of the turtle's stamps. If *n* is not
   given, delete all stamps. If *n* is positive, delete the first *n* stamps.
   If *n* is negative, delete the last *n* stamps, so -2 deletes the last two.

```python
>>> for i in range(8):
...     unused_stamp_id = turtle.stamp()
...     turtle.fd(30)
>>> turtle.clearstamps(2)
>>> turtle.clearstamps(-2)
>>> turtle.clearstamps()
```

**`undo()`**

   Undo the last turtle action. Calling `undo` repeatedly undoes one
   action at a time. The number of actions that can be undone is set by the
   size of the undo buffer, see `setundobuffer`.

```python
>>> for i in range(4):
...     turtle.fd(50); turtle.lt(80)
...
>>> for i in range(8):
...     turtle.undo()
```

**`speed(speed=None)`**

   :param speed: an integer, a string or `None`

   Return or set the turtle's speed. If *speed* is not given, return the
   current speed. Otherwise set the turtle's speed to an integer from 0 to 10.
   A number above 0.5 and below 10.5 is rounded to the nearest integer. Any
   other number sets the speed to 0. You can also use these names instead of
   numbers:

   * "fastest": 0
   * "fast": 10
   * "normal": 6
   * "slow": 3
   * "slowest": 1

   Speeds from 1 to 10 give increasingly faster animation of line drawing and
   turtle turning. A speed of 0 means that no animation takes place:
   `forward` and `back` make the turtle jump, and likewise
   `left` and `right` make the turtle turn instantly.

```python
>>> turtle.speed()
3
>>> turtle.speed('normal')
>>> turtle.speed()
6
>>> turtle.speed(9)
>>> turtle.speed()
9
```

#### Tell Turtle's state

**`position()`**

              pos()

   Return the turtle's current location (x,y) as a `Vec2D` vector.

```python
>>> turtle.pos()
(440.00,-0.00)
```

**`towards(x, y=None)`**

   :param x: a number or a pair/vector of numbers or a turtle instance
   :param y: a number if *x* is a number, else `None`

   Return the angle of the line from the turtle's position to (x,y). If *y* is
   `None`, *x* must be a pair of coordinates, a `Vec2D`, for example
   as returned by `pos`, or another turtle. The angle is measured from
   the turtle's start orientation, which depends on the turtle mode, see
   `mode`.

```python
>>> turtle.goto(10, 10)
>>> turtle.towards(0,0)
225.0
```

**`xcor()`**

   Return the turtle's x coordinate.

```python
>>> turtle.home()
>>> turtle.left(50)
>>> turtle.forward(100)
>>> turtle.pos()
(64.28,76.60)
>>> print(round(turtle.xcor(), 5))
64.27876
```

**`ycor()`**

   Return the turtle's y coordinate.

```python
>>> turtle.home()
>>> turtle.left(60)
>>> turtle.forward(100)
>>> print(turtle.pos())
(50.00,86.60)
>>> print(round(turtle.ycor(), 5))
86.60254
```

**`heading()`**

   Return the turtle's current heading. The value depends on the turtle mode,
   see `mode`.

```python
>>> turtle.home()
>>> turtle.left(67)
>>> turtle.heading()
67.0
```

**`distance(x, y=None)`**

   :param x: a number or a pair/vector of numbers or a turtle instance
   :param y: a number if *x* is a number, else `None`

   Return the distance from the turtle to (x,y) in turtle step units. If *y* is
   `None`, *x* must be a pair of coordinates, a `Vec2D`, for example
   as returned by `pos`, or another turtle.

```python
>>> turtle.home()
>>> turtle.distance(30,40)
50.0
>>> turtle.distance((30,40))
50.0
>>> joe = Turtle()
>>> joe.forward(77)
>>> turtle.distance(joe)
77.0
```

#### Settings for measurement

**`degrees(fullcircle=360.0)`**

   :param fullcircle: a number

   Set the angle measurement units to degrees. The number of degrees in a full
   circle is set to *fullcircle*, which defaults to 360.

```python
>>> turtle.home()
>>> turtle.left(90)
>>> turtle.heading()
90.0

>>> # Change angle measurement unit to grad (also known as gon,
>>> # grade, or gradian and equals 1/100-th of the right angle.)
>>> turtle.degrees(400.0)
>>> turtle.heading()
100.0
>>> turtle.degrees(360)
>>> turtle.heading()
90.0
```

**`radians()`**

   Set the angle measurement units to radians.  Equivalent to
   `degrees(2 * math.pi)`.

```python
>>> turtle.home()
>>> turtle.left(90)
>>> turtle.heading()
90.0
>>> turtle.radians()
>>> turtle.heading()
1.5707963267948966
```

```python
>>> turtle.degrees(360)
```

#### Pen control

##### Drawing state

**`pendown()`**

              pd()
              down()

   Lower the pen. The turtle draws a line when it moves.

**`penup()`**

              pu()
              up()

   Lift the pen. The turtle does not draw when it moves.

**`pensize(width=None)`**

              width(width=None)

   :param width: a positive number or `None`

   Return or set the line thickness. If *width* is not given, return the
   current pensize. If resizemode is set to "auto" and the turtle shape is a
   polygon, that polygon is drawn with the same line thickness.

```python
>>> turtle.pensize()
1
>>> turtle.pensize(10)   # from here on lines of width 10 are drawn
```

**`pen(pen=None, **pendict)`**

   :param pen: a dictionary or `None`
   :param pendict: keyword arguments with the keys below

   Return or set the pen's attributes. The attributes are returned as a
   dictionary with the following keys and values:

   * "shown": `True` or `False`
   * "pendown": `True` or `False`
   * "pencolor": a color string or a color tuple
   * "fillcolor": a color string or a color tuple
   * "pensize": a positive number
   * "speed": a number from 0 to 10
   * "resizemode": "auto", "user" or "noresize"
   * "stretchfactor": a pair of positive numbers
   * "shearfactor": a number
   * "outline": a positive number
   * "tilt": a number

   Such a dictionary can be passed as *pen* to restore a former pen state. The
   attributes can also be given as keyword arguments, which can be used to set
   several of them in one statement.

```python
>>> turtle.pen(fillcolor="black", pencolor="red", pensize=10)
>>> turtle.pen()
{'shown': True, 'pendown': True, 'pencolor': 'red', 'fillcolor': 'black',
 'pensize': 10, 'speed': 9, 'resizemode': 'noresize',
 'stretchfactor': (1.0, 1.0), 'shearfactor': 0.0, 'outline': 1,
 'tilt': 0.0}
>>> penstate = turtle.pen()
>>> turtle.color("yellow", "")
>>> turtle.penup()
>>> turtle.pen()["pencolor"]
'yellow'
>>> # restore the saved pen state, but with a green fill
>>> turtle.pen(penstate, fillcolor="green")
>>> turtle.pen()["pencolor"]
'red'
>>> turtle.pen()["fillcolor"]
'green'
```

**`isdown()`**

   Return `True` if the pen is down, `False` if it's up.

```python
>>> turtle.penup()
>>> turtle.isdown()
False
>>> turtle.pendown()
>>> turtle.isdown()
True
```

##### Color control

**`pencolor()`**

              pencolor(color, /)
              pencolor(r, g, b, /)

   Return or set the pencolor.

   Four input formats are allowed:

   `pencolor()`
      Return the current pencolor as color specification string or
      as a tuple (see example).  May be used as input to another
      `color`, `pencolor`, `fillcolor` or `bgcolor`
      call.

   `pencolor(colorstring)`
      Set the pencolor to *colorstring*, which is a Tk color specification
      string, such as `"red"`, `"yellow"`, or `"#33cc8c"`.

   `pencolor((r, g, b))`
      Set the pencolor to the RGB color represented by the tuple of *r*, *g*,
      and *b*. Each of *r*, *g*, and *b* must be between 0 and colormode, where
      colormode is either 1.0 or 255 (see `colormode`).

   `pencolor(r, g, b)`
      Set the pencolor to the RGB color represented by *r*, *g*, and *b*.
      Each of *r*, *g*, and *b* must be between 0 and colormode.

   If the turtle shape is a polygon, the outline of that polygon is drawn with
   the newly set pencolor.

```python
>>> colormode()
1.0
>>> turtle.pencolor()
'red'
>>> turtle.pencolor("brown")
>>> turtle.pencolor()
'brown'
>>> tup = (0.2, 0.8, 0.55)
>>> turtle.pencolor(tup)
>>> turtle.pencolor()
(0.2, 0.8, 0.5490196078431373)
>>> colormode(255)
>>> turtle.pencolor()
(51.0, 204.0, 140.0)
>>> turtle.pencolor('#32c18f')
>>> turtle.pencolor()
(50.0, 193.0, 143.0)
```

**`fillcolor()`**

              fillcolor(color, /)
              fillcolor(r, g, b, /)

   Return or set the fillcolor.

   Four input formats are allowed:

   `fillcolor()`
      Return the current fillcolor as color specification string, possibly
      in tuple format (see example).  May be used as input to another
      `color`, `pencolor`, `fillcolor` or `bgcolor`
      call.

   `fillcolor(colorstring)`
      Set the fillcolor to *colorstring*, which is a Tk color specification
      string, such as `"red"`, `"yellow"`, or `"#33cc8c"`.

   `fillcolor((r, g, b))`
      Set the fillcolor to the RGB color represented by the tuple of *r*, *g*,
      and *b*. Each of *r*, *g*, and *b* must be between 0 and colormode, where
      colormode is either 1.0 or 255 (see `colormode`).

   `fillcolor(r, g, b)`
      Set the fillcolor to the RGB color represented by *r*, *g*, and *b*. Each
      of *r*, *g*, and *b* must be between 0 and colormode.

   If the turtle shape is a polygon, the interior of that polygon is drawn
   with the newly set fillcolor.

```python
>>> turtle.fillcolor("violet")
>>> turtle.fillcolor()
'violet'
>>> turtle.pencolor()
(50.0, 193.0, 143.0)
>>> turtle.fillcolor((50, 193, 143))  # Integers, not floats
>>> turtle.fillcolor()
(50.0, 193.0, 143.0)
>>> turtle.fillcolor('#ffffff')
>>> turtle.fillcolor()
(255.0, 255.0, 255.0)
```

**`color()`**

              color(color, /)
              color(r, g, b, /)
              color(pencolor, fillcolor, /)

   Return or set the pencolor and fillcolor.

   Several input formats are allowed. They use 0 to 3 arguments as
   follows:

   `color()`
      Return the current pencolor and the current fillcolor as a pair of color
      specification strings or tuples as returned by `pencolor` and
      `fillcolor`.

   `color(colorstring)`, `color((r,g,b))`, `color(r,g,b)`
      Inputs as in `pencolor`. Set both the pencolor and the fillcolor
      to the given value.

   `color(colorstring1, colorstring2)`, `color((r1,g1,b1), (r2,g2,b2))`
      Equivalent to `pencolor(colorstring1)` and `fillcolor(colorstring2)`
      and analogously if the other input format is used.

   If the turtle shape is a polygon, the outline and interior of that polygon
   are drawn with the newly set colors.

```python
>>> turtle.color("red", "green")
>>> turtle.color()
('red', 'green')
>>> color("#285078", "#a0c8f0")
>>> color()
((40.0, 80.0, 120.0), (160.0, 200.0, 240.0))
```

See also: Screen method `colormode`.

##### Filling

```python
>>> turtle.home()
```

**`filling()`**

   Return `True` if the turtle is filling, `False` otherwise.

```python
>>> turtle.begin_fill()
>>> if turtle.filling():
...    turtle.pensize(5)
... else:
...    turtle.pensize(3)
```

**`fill()`**

   Fill the shape drawn in the `with` block.

```python
>>> turtle.color("black", "red")
>>> with turtle.fill():
...     turtle.circle(80)
```

   `fill` is a `context manager`, so using it is the same as
   calling `begin_fill` before the block and `end_fill` after it:

```python
>>> turtle.color("black", "red")
>>> turtle.begin_fill()
>>> turtle.circle(80)
>>> turtle.end_fill()
```

   New in version 3.14

**`begin_fill()`**

   Call just before drawing a shape to be filled. The shape is filled by the
   next call to `end_fill`.

**`end_fill()`**

   Fill the shape drawn after the last call to `begin_fill`.

   If the shape crosses itself or several shapes overlap, whether the
   overlapping parts are filled depends on the operating system, the type of
   overlap and how many there are. For example, the turtle star above may be
   either all yellow or have some white regions.

```python
>>> turtle.color("black", "red")
>>> turtle.begin_fill()
>>> turtle.circle(80)
>>> turtle.end_fill()
```

##### More drawing control

**`reset()`**

   Delete the turtle's drawings and re-center the turtle. The turtle's
   settings are restored to their default values.

```python
>>> turtle.goto(0,-22)
>>> turtle.left(100)
>>> turtle.position()
(0.00,-22.00)
>>> turtle.heading()
100.0
>>> turtle.reset()
>>> turtle.position()
(0.00,0.00)
>>> turtle.heading()
0.0
```

**`clear()`**

   Delete the turtle's drawings from the screen. The state and position of the
   turtle as well as the drawings of other turtles are not affected.

**`write(arg, move=False, align="left", font=("Arial", 8, "normal"))`**

   :param arg: an object
   :param move: a boolean
   :param align: a string
   :param font: a tuple of a string, an integer and a string

   Write text at the current turtle position. The text is the string
   representation of *arg*. *align* is one of the strings "left", "center" or
   "right" and says how the text is placed relative to the turtle position.
   *font* is a triple of font name, font size and font type. If *move* is
   `True`, the pen is moved to the bottom-right corner of the text.

```python
>>> turtle.write("Home = ", True, align="center")
>>> turtle.write((0,0), True)
```

#### Turtle state

##### Visibility

**`hideturtle()`**

              ht()

   Make the turtle invisible. If the pen is down, movement still draws.

**`showturtle()`**

              st()

   Make the turtle visible.

**`isvisible()`**

   Return `True` if the turtle is visible, `False` if it's hidden.

```python
>>> turtle.hideturtle()
>>> turtle.isvisible()
False
>>> turtle.showturtle()
>>> turtle.isvisible()
True
```

##### Appearance

**`shape(name=None)`**

   :param name: a string or `None`

   Set the turtle shape to the named shape. If *name* is not given, return the
   name of the current shape. The shape must exist in the
   `TurtleScreen`'s shape list. Initially there are the following
   shapes: "arrow", "turtle", "circle", "square", "triangle" and "classic". To
   add shapes, see the `Screen` method `register_shape`.

```python
>>> turtle.shape()
'classic'
>>> turtle.shape("turtle")
>>> turtle.shape()
'turtle'
```

**`resizemode(rmode=None)`**

   :param rmode: a string or `None`

   Set the resizemode to "auto", "user" or "noresize". If *rmode* is not
   given, return the current resizemode. The different resizemodes have the
   following effects:

   - "auto": the turtle is resized according to the value of `pensize`.
   - "user": the turtle is resized according to the stretch factors and
     outline width, which are set by `shapesize`.
   - "noresize": the turtle is not resized.

   `resizemode("user")` is called by `shapesize` when used with
   arguments.

```python
>>> turtle.resizemode()
'noresize'
>>> turtle.resizemode("auto")
>>> turtle.resizemode()
'auto'
```

**`shapesize(stretch_wid=None, stretch_len=None, outline=None)`**

              turtlesize(stretch_wid=None, stretch_len=None, outline=None)

   :param stretch_wid: a positive number or `None`
   :param stretch_len: a positive number or `None`
   :param outline: a positive number or `None`

   Return or set the turtle's stretch factors and outline width. If no
   arguments are given, return the current values. Otherwise set resizemode to
   "user", so that the turtle is displayed stretched according to its stretch
   factors:

   - *stretch_wid*: the stretch factor perpendicular to the turtle's heading
   - *stretch_len*: the stretch factor in the direction of the turtle's
     heading
   - *outline*: the width of the shape's outline

   For example, `shapesize(2, 1)` makes the turtle twice as wide without
   changing its length. If only *stretch_wid* is given, *stretch_len* is set to
   the same value.

```python
>>> turtle.shapesize()
(1.0, 1.0, 1)
>>> turtle.resizemode("user")
>>> turtle.shapesize(5, 5, 12)
>>> turtle.shapesize()
(5, 5, 12)
>>> turtle.shapesize(outline=8)
>>> turtle.shapesize()
(5, 5, 8)
```

**`shearfactor(shear=None)`**

   :param shear: a number or `None`

   Return or set the current shear factor. Shearing slants the turtle shape,
   like the slant of italic letters. The shear factor says how much it is
   slanted: 0 is not slanted at all, and the larger the number, the stronger
   the slant. Negative numbers slant the other way. If *shear* is not given,
   return the current shear factor. Otherwise slant the turtle shape
   accordingly and set resizemode to "user". The turtle's heading does not
   change. Precisely, the shear factor is the tangent of the shear angle.

```python
>>> turtle.shape("circle")
>>> turtle.shapesize(5,2)
>>> turtle.shearfactor(0.5)
>>> turtle.shearfactor()
0.5
```

**`tilt(angle)`**

   :param angle: a number

   Turn the turtle shape by *angle* from its current tilt angle. The turtle's
   heading does not change, so the turtle keeps moving in the same direction.
   See `tiltangle`.

```python
>>> turtle.reset()
>>> turtle.shape("circle")
>>> turtle.shapesize(5,2)
>>> turtle.tilt(30)
>>> turtle.fd(50)
>>> turtle.tilt(30)
>>> turtle.fd(50)
```

**`tiltangle(angle=None)`**

   :param angle: a number or `None`

   Return or set the current tilt angle. The tilt angle is the angle between
   the direction the turtle shape points in and the direction the turtle moves
   in. Normally the shape points in the direction of movement, so the tilt
   angle is 0. If *angle* is given, turn the turtle shape to that tilt angle,
   no matter what it was before, and set resizemode to "user". The turtle's
   heading does not change. If *angle* is not given, return the current tilt
   angle.

```python
>>> turtle.reset()
>>> turtle.shape("circle")
>>> turtle.shapesize(5,2)
>>> turtle.tilt(45)
>>> turtle.tiltangle()
45.0
```

**`shapetransform(t11=None, t12=None, t21=None, t22=None)`**

   :param t11: a number or `None`
   :param t12: a number or `None`
   :param t21: a number or `None`
   :param t22: a number or `None`

   Return or set the transformation matrix of the turtle shape. The matrix
   combines the stretch factors, the shear factor and the tilt angle of the
   turtle shape into four numbers: *t11* and *t12* form its first row, *t21*
   and *t22* its second. If none of them are given, return the current matrix
   as a tuple of four numbers. Otherwise set the given elements and update the
   stretch factors, shear factor and tilt angle accordingly.
   `t11 * t22 - t12 * t21` must not be zero, otherwise an error is raised.

```python
>>> turtle = Turtle()
>>> turtle.shape("square")
>>> turtle.shapesize(4,2)
>>> turtle.shearfactor(-0.5)
>>> turtle.shapetransform()
(4.0, -1.0, -0.0, 2.0)
```

**`get_shapepoly()`**

   Return the points that form the outline of the current turtle shape
   as a tuple of `(x, y)` coordinate pairs. These points can be used
   to define a new shape or parts of a `compound shape`.

```python
>>> turtle.shape("square")
>>> turtle.shapetransform(4, -1, 0, 2)
>>> turtle.get_shapepoly()
((50, -20), (30, 20), (-50, 20), (-30, -20))
```

#### Using events

**`onclick(fun, btn=1, add=None)`**

   :param fun: a function with two arguments or `None`
   :param btn: an integer
   :param add: a boolean or `None`

   Bind *fun* to mouse-click events on this turtle. *fun* is called with the
   coordinates of the clicked point on the canvas. If *fun* is `None`,
   existing bindings are removed. *btn* is the number of the mouse button and
   defaults to 1, the left mouse button. If *add* is `True`, a new binding
   is added, otherwise it replaces a previous binding. Example for the
   anonymous turtle, that is, the procedural way:

```python
>>> def turn(x, y):
...     left(180)
...
>>> onclick(turn)  # Now clicking into the turtle will turn it.
>>> onclick(None)  # event-binding will be removed
```

**`onrelease(fun, btn=1, add=None)`**

   :param fun: a function with two arguments or `None`
   :param btn: an integer
   :param add: a boolean or `None`

   Bind *fun* to mouse-button-release events on this turtle. *fun* is called
   with the coordinates of the point on the canvas where the mouse button is
   released. If *fun* is `None`, existing bindings are removed. *btn* is the
   number of the mouse button and defaults to 1, the left mouse button. If
   *add* is `True`, a new binding is added, otherwise it replaces a previous
   binding.

```python
>>> class MyTurtle(Turtle):
...     def glow(self,x,y):
...         self.fillcolor("red")
...
...     def unglow(self,x,y):
...         self.fillcolor("")
...
>>> turtle = MyTurtle()
>>> turtle.onclick(turtle.glow)     # clicking on turtle turns fillcolor red,
>>> turtle.onrelease(turtle.unglow) # releasing turns it to transparent.
```

**`ondrag(fun, btn=1, add=None)`**

   :param fun: a function with two arguments or `None`
   :param btn: an integer
   :param add: a boolean or `None`

   Bind *fun* to mouse-move events on this turtle. *fun* is called with the
   coordinates of the mouse pointer on the canvas. If *fun* is `None`,
   existing bindings are removed. *btn* is the number of the mouse button and
   defaults to 1, the left mouse button. If *add* is `True`, a new binding
   is added, otherwise it replaces a previous binding. Every sequence of
   mouse-move events on a turtle is preceded by a mouse-click event on that
   turtle.

```python
>>> turtle.ondrag(turtle.goto)
```

   Clicking and dragging the turtle then moves it across the screen, drawing
   by hand if the pen is down.

#### Special Turtle methods

**`poly()`**

   Record the vertices of a polygon drawn in the `with` block. The
   first and last vertices will be connected.

```python
>>> with turtle.poly():
...     turtle.forward(100)
...     turtle.right(60)
...     turtle.forward(100)
```

   `poly` is a `context manager`, so using it is the same as
   calling `begin_poly` before the block and `end_poly` after it:

```python
>>> turtle.begin_poly()
>>> turtle.forward(100)
>>> turtle.right(60)
>>> turtle.forward(100)
>>> turtle.end_poly()
```

   New in version 3.14

**`begin_poly()`**

   Start recording the vertices of a polygon. The current turtle position is
   the first vertex of the polygon.

**`end_poly()`**

   Stop recording the vertices of a polygon. The current turtle position is
   the last vertex of the polygon. This will be connected with the first vertex.

**`get_poly()`**

   Return the last recorded polygon.

```python
>>> turtle.home()
>>> turtle.begin_poly()
>>> turtle.fd(100)
>>> turtle.left(20)
>>> turtle.fd(30)
>>> turtle.left(60)
>>> turtle.fd(50)
>>> turtle.end_poly()
>>> p = turtle.get_poly()
>>> register_shape("myFavouriteShape", p)
```

**`clone()`**

   Create and return a clone of the turtle. The clone has the same position,
   heading and turtle properties.

```python
>>> leonel = Turtle()
>>> marco = leonel.clone()
```

**`getturtle()`**

              getpen()

   Return the Turtle object itself.

   Call `getturtle()` to get the turtle used by functions such as
   `forward` and `left`:

```python
>>> pet = getturtle()
>>> pet.fd(50)
>>> pet
<turtle.Turtle object at 0x...>
```

**`getscreen()`**

   Return the `TurtleScreen` object the turtle is drawing on.
   TurtleScreen methods can then be called for that object.

```python
>>> ts = turtle.getscreen()
>>> ts
<turtle._Screen object at 0x...>
>>> ts.bgcolor("pink")
```

**`setundobuffer(size)`**

   :param size: an integer or `None`

   Set or disable the undo buffer. If *size* is an integer, an empty undo
   buffer of the given size is installed. *size* is the maximum number of
   turtle actions that can be undone by `undo`. If *size* is `None`,
   the undo buffer is disabled.

```python
>>> turtle.setundobuffer(42)
```

**`undobufferentries()`**

   Return the number of entries in the undo buffer.

```python
>>> while turtle.undobufferentries():
...     turtle.undo()
```

### Screen methods and functions

Most of the examples in this section refer to a TurtleScreen instance called
`screen`.

```python
>>> screen = Screen()
```

#### Window control

**`bgcolor()`**

              bgcolor(color, /)
              bgcolor(r, g, b, /)

   Return or set the background color of the TurtleScreen.

   Four input formats are allowed:

   `bgcolor()`
      Return the current background color as a color specification string or
      as a tuple (see example).  May be used as input to another
      `color`, `pencolor`, `fillcolor` or `bgcolor`
      call.

   `bgcolor(colorstring)`
      Set the background color to *colorstring*, which is a Tk color
      specification string, such as `"red"`, `"yellow"`, or `"#33cc8c"`.

   `bgcolor((r, g, b))`
      Set the background color to the RGB color represented by the tuple of
      *r*, *g*, and *b*.
      Each of *r*, *g*, and *b* must be between 0 and colormode, where
      colormode is either 1.0 or 255 (see `colormode`).

   `bgcolor(r, g, b)`
      Set the background color to the RGB color represented by *r*, *g*, and
      *b*. Each of *r*, *g*, and *b* must be between 0 and colormode.

```python
>>> screen.bgcolor("orange")
>>> screen.bgcolor()
'orange'
>>> screen.bgcolor("#800080")
>>> screen.bgcolor()
(128.0, 0.0, 128.0)
```

**`bgpic(picname=None)`**

   :param picname: a string or `None`

   Set the background image or return the name of the current one. If
   *picname* is the name of an image file (PNG, GIF, PGM, and PPM), set that
   image as the background. If *picname* is `"nopic"`, delete the background
   image, if present. If *picname* is `None`, return the filename of the
   current background image.

```python
>>> screen.bgpic()
'nopic'
>>> screen.bgpic("landscape.gif")
>>> screen.bgpic()
'landscape.gif'
```

**`clear()`**

   **Note:**
      This TurtleScreen method is available as a global function only under the
      name `clearscreen`.  The global function `clear` is a different one
      derived from the Turtle method `clear`.

**`clearscreen()`**

   Delete all drawings and all turtles from the TurtleScreen.  Reset the now
   empty TurtleScreen to its initial state: white background, no background
   image, no event bindings and tracing on.

**`reset()`**

   **Note:**
      This TurtleScreen method is available as a global function only under the
      name `resetscreen`.  The global function `reset` is another one
      derived from the Turtle method `reset`.

**`resetscreen()`**

   Reset all turtles on the screen to their initial state.

**`screensize(canvwidth=None, canvheight=None, bg=None)`**

   :param canvwidth: a positive integer or `None`
   :param canvheight: a positive integer or `None`
   :param bg: a colorstring or `None`

   Resize the canvas the turtles are drawing on. *canvwidth* and *canvheight*
   are the new width and height of the canvas in pixels, and *bg* is the new
   background color. If no arguments are given, return the current canvas
   width and height.

   The drawing window is not altered. To see hidden parts of the canvas, use
   the scrollbars. This can make visible those parts of a drawing which were
   outside the canvas before, for example to find a turtle that has wandered
   off the canvas.

```python
>>> screen.screensize()
(400, 300)
>>> screen.screensize(2000,1500)
>>> screen.screensize()
(2000, 1500)
```

**`setworldcoordinates(llx, lly, urx, ury)`**

   :param llx: a number
   :param lly: a number
   :param urx: a number
   :param ury: a number

   Set up a user-defined coordinate system. *llx* and *lly* are the x and y
   coordinates of the lower left corner of the canvas. *urx* and *ury* are the
   x and y coordinates of the upper right corner. Switch to mode "world" if
   necessary, which performs a reset. If mode "world" is already active, all
   drawings are redrawn according to the new coordinates. In user-defined
   coordinate systems, angles may appear distorted, see `mode`.

```python
>>> screen.reset()
>>> screen.setworldcoordinates(-50,-7.5,50,7.5)
>>> for _ in range(72):
...     left(10)
...
>>> for _ in range(8):
...     left(45); fd(2)   # a regular octagon
```

```python
>>> screen.reset()
>>> for t in turtles():
...      t.reset()
```

#### Animation control

**`no_animation()`**

   Temporarily turn off turtle animation. The code inside the `with`
   block is not animated. Once the block is exited, the drawing appears. This
   is useful for drawing complex shapes where even the fastest speed setting
   is too slow.

```python
>>> with screen.no_animation():
...     for dist in range(2, 400, 2):
...         fd(dist)
...         rt(90)
```

   New in version 3.14

**`delay(delay=None)`**

   :param delay: a nonnegative integer or `None`

   Return or set the drawing delay in milliseconds. This is approximately the
   time interval between two consecutive canvas updates. The longer the
   drawing delay, the slower the animation.

```python
>>> screen.delay()
10
>>> screen.delay(5)
>>> screen.delay()
5
```

**`tracer(n=None, delay=None)`**

   :param n: a nonnegative integer or `None`
   :param delay: a nonnegative integer or `None`

   Turn turtle animation on or off and set the drawing delay. If *n* is given,
   only every n-th regular screen update is performed, which can be used to
   speed up the drawing of complex graphics. If *n* is 0, animation is turned
   off and the screen is only updated by calling `update`. If *delay* is
   given, it sets the drawing delay, see `delay`. When called without
   arguments, return the current value of *n*.

```python
>>> screen.tracer(8, 25)
>>> dist = 2
>>> for i in range(200):
...     fd(dist)
...     rt(90)
...     dist += 2
```

**`update()`**

   Perform a TurtleScreen update. To be used when `tracer` is turned off.

See also the RawTurtle/Turtle method `speed`.

#### Using screen events

**`listen(xdummy=None, ydummy=None)`**

   :param xdummy: ignored
   :param ydummy: ignored

   Set focus on the `TurtleScreen` so that it receives key events. The
   two dummy arguments are only there so that `listen` can be passed to
   `onclick`.

**`onkey(fun, key)`**

              onkeyrelease(fun, key)

   :param fun: a function with no arguments or `None`
   :param key: a string

   Bind *fun* to the key-release event of *key*. *key* is a key, such as
   "a", or a key symbol, such as "space". If *fun* is `None`, the event
   binding is removed. To be able to receive key events, the
   `TurtleScreen` must have focus, see `listen`.

```python
>>> def f():
...     fd(50)
...     lt(60)
...
>>> screen.onkey(f, "Up")
>>> screen.listen()
```

   The turtle can then be moved by repeatedly pressing the up-arrow key,
   drawing a hexagon.

**`onkeypress(fun, key=None)`**

   :param fun: a function with no arguments or `None`
   :param key: a string or `None`

   Bind *fun* to the key-press event of *key*. *key* is a key, such as "a",
   or a key symbol, such as "space". If *key* is not given, *fun* is bound to
   the key-press event of any key. If *fun* is `None`, the event binding is
   removed. To be able to receive key events, the `TurtleScreen` must
   have focus, see `listen`.

```python
>>> def f():
...     fd(50)
...     lt(60)
...
>>> screen.onkeypress(f, "Up")
>>> screen.listen()
```

   The turtle can then be moved by pressing or holding down the up-arrow key,
   drawing a hexagon.

**`onclick(fun, btn=1, add=None)`**

              onscreenclick(fun, btn=1, add=None)

   :param fun: a function with two arguments or `None`
   :param btn: an integer
   :param add: a boolean or `None`

   Bind *fun* to mouse-click events on this screen. *fun* is called with the
   coordinates of the clicked point on the canvas. If *fun* is `None`,
   existing bindings are removed. *btn* is the number of the mouse button and
   defaults to 1, the left mouse button. If *add* is `True`, a new binding
   is added, otherwise it replaces a previous binding.

   Example for a TurtleScreen instance named `screen` and a Turtle instance
   named `turtle`:

```python
>>> screen.onclick(turtle.goto) # Subsequently clicking into the TurtleScreen will
>>>                             # make the turtle move to the clicked point.
>>> screen.onclick(None)        # remove event binding again
```

   **Note:**
      This TurtleScreen method is available as a global function only under the
      name `onscreenclick`.  The global function `onclick` is another one
      derived from the Turtle method `onclick`.

**`ontimer(fun, t=0)`**

   :param fun: a function with no arguments
   :param t: a nonnegative number

   Install a timer that calls *fun* after *t* milliseconds.

```python
>>> running = True
>>> def f():
...     if running:
...         fd(50)
...         lt(60)
...         screen.ontimer(f, 250)
>>> f()  # makes the turtle march around
>>> running = False
```

**`mainloop()`**

              done()

   Start the event loop by calling Tkinter's `tkinter.Misc.mainloop`
   method. Must be the last statement in a turtle graphics program. Must
   *not* be used if a script is run from within IDLE in -n mode (see
   `idle-no-subprocess`).

#### Input methods

**`textinput(title, prompt)`**

   :param title: a string
   :param prompt: a string

   Pop up a dialog window for input of a string. *title* is the title of the
   dialog window and *prompt* is a text describing what information to input.
   Return the string entered. If the dialog is canceled, return `None`.

```python
>>> screen.textinput("NIM", "Name of first player:")
```

**`numinput(title, prompt, default=None, minval=None, maxval=None)`**

   :param title: a string
   :param prompt: a string
   :param default: a number or `None`
   :param minval: a number or `None`
   :param maxval: a number or `None`

   Pop up a dialog window for input of a number. *title* is the title of the
   dialog window and *prompt* is a text describing what numerical information
   to input. *default* is the default value, *minval* and *maxval* are the
   minimum and maximum values for input. If these are given and the number
   entered is not between *minval* and *maxval*, a hint is issued and the
   dialog remains open for correction. Return the number entered. If the
   dialog is canceled, return `None`.

```python
>>> screen.numinput("Poker", "Your stakes:", 1000, minval=10, maxval=10000)
```

#### Settings and special methods

**`mode(mode=None)`**

   :param mode: a string or `None`

   Set the turtle mode and perform a reset. *mode* is one of the strings
   "standard", "logo" or "world". If *mode* is not given, return the current
   mode.

   Mode "standard" is compatible with the old `turtle` module. Mode
   "logo" is compatible with most Logo turtle graphics. Mode "world" uses
   user-defined world coordinates, see `setworldcoordinates`. In this
   mode, angles appear distorted if the x and y units are not of equal length.

   ============ ========================= ===================
       Mode      Initial turtle heading     positive angles
   ============ ========================= ===================
    "standard"    to the right (east)       counterclockwise
      "logo"        upward    (north)         clockwise
   ============ ========================= ===================

```python
>>> mode("logo")  # resets turtle heading to north
>>> mode()
'logo'
```

**`colormode(cmode=None)`**

   :param cmode: a number or `None`

   Return the colormode or set it to 1.0 or 255. After setting it, the *r*,
   *g* and *b* values of color triples have to be between 0 and *cmode*.

```python
>>> screen.colormode(1)
>>> turtle.pencolor(240, 160, 80)
Traceback (most recent call last):
     ...
turtle.TurtleGraphicsError: bad color sequence: (240, 160, 80)
>>> screen.colormode()
1.0
>>> screen.colormode(255)
>>> screen.colormode()
255
>>> turtle.pencolor(240,160,80)
```

**`getcanvas()`**

   Return the Canvas of this TurtleScreen.  Useful for insiders who know what to
   do with a Tkinter Canvas.

```python
>>> cv = screen.getcanvas()
>>> cv
<turtle.ScrolledCanvas object ...>
```

**`getshapes()`**

   Return a list of names of all currently available turtle shapes.

```python
>>> screen.getshapes()
['arrow', 'blank', 'circle', ..., 'turtle']
```

**`register_shape(name, shape=None)`**

              addshape(name, shape=None)

   :param name: a string
   :param shape: a string, a tuple of pairs of numbers, a `Shape`
                 object or `None`

   Add a turtle shape to the TurtleScreen's shape list. It can be called in
   four different ways:

   (1) *name* is the name of an image file (PNG, GIF, PGM, and PPM) and
       *shape* is `None`: Install the corresponding image shape.
       >>> screen.register_shape("turtle.gif")

   (2) *name* is an arbitrary string and *shape* is the name of an image file
       (PNG, GIF, PGM, and PPM): Install the corresponding image shape.
       >>> screen.register_shape("turtle", "turtle.gif")

   (3) *name* is an arbitrary string and *shape* is a tuple of pairs of
       coordinates: Install the corresponding polygon shape.

```python
>>> screen.register_shape("triangle", ((5,-3), (0,5), (-5,-3)))
```

   (4) *name* is an arbitrary string and *shape* is a (compound) `Shape`
       object: Install the corresponding compound shape.

   Image shapes do not rotate when turning the turtle, so they do not display
   the heading of the turtle. To use a registered shape, call `shape`
   with its name.

   Changed in version 3.14
      Added support for PNG, PGM, and PPM image formats.
      Both a shape name and an image file name can be specified.

**`turtles()`**

   Return the list of turtles on the screen.

```python
>>> for turtle in screen.turtles():
...     turtle.color("red")
```

**`window_height()`**

   Return the height of the turtle window.

```python
>>> screen.window_height()
480
```

**`window_width()`**

   Return the width of the turtle window.

```python
>>> screen.window_width()
640
```

**`save(filename, *, overwrite=False)`**

   :param filename: a string
   :param overwrite: a boolean

   Save the current drawing and the turtles as a PostScript file. *filename*
   is the path of the file to create. It must end with `".ps"` or
   `".eps"`. If a file with that name already exists, a
   `FileExistsError` is raised, unless *overwrite* is `True`.
   *overwrite* must be given by name, as in `overwrite=True`.

```python
>>> screen.save("my_drawing.ps")
>>> screen.save("my_drawing.ps", overwrite=True)
```

   New in version 3.14

#### Screen-only methods

**`bye()`**

   Close the turtle graphics window.

**`exitonclick()`**

   Bind `bye` to mouse clicks on the screen and start the event loop.
   Clicking on the screen then closes the turtle graphics window. If the
   configuration value `using_IDLE` is `True`, the event loop is not
   started, see `mainloop`.

**`setup(width=_CFG["width"], height=_CFG["height"], startx=_CFG["leftright"], starty=_CFG["topbottom"])`**

   :param width: an integer or a float
   :param height: an integer or a float
   :param startx: an integer or `None`
   :param starty: an integer or `None`

   Set the size and position of the main window.

   *width* and *height* are the size of the window. As integers they are sizes
   in pixels, as floats they are fractions of the screen, so 0.5 is half the
   screen. The defaults are 50% of the screen width and 75% of its height.

   *startx* and *starty* are the position of the window. If positive, they are
   the distance in pixels from the left and top edges of the screen, if
   negative from the right and bottom edges. If `None`, the window is
   centered in that direction.

   The default values of all arguments are stored in the configuration
   dictionary and can be changed with a `turtle.cfg` file.

```python
>>> screen.setup(width=200, height=200, startx=0, starty=0)
>>> # sets window to 200x200 pixels, in upper left of screen
>>> screen.setup(width=0.75, height=0.5)
>>> # sets window to 75% of screen by 50% of screen and centers
```

**`title(titlestring)`**

   :param titlestring: a string

   Set the title of the turtle window to *titlestring*. The title is shown in
   the title bar of the turtle graphics window.

```python
>>> screen.title("Welcome to the turtle zoo!")
```

### Public classes

**`RawTurtle(canvas)`**

           RawPen(canvas)

   :param canvas: a `tkinter.Canvas`, a `ScrolledCanvas` or a
                  `TurtleScreen`

   Create a turtle. The turtle has all the methods described in
   `turtle-methods`.

**`Turtle()`**

   Subclass of RawTurtle, has the same interface but draws on a default
   `Screen` object created automatically when needed for the first time.

**`TurtleScreen(cv)`**

   :param cv: a `tkinter.Canvas`

   Provides the screen-oriented methods, such as `bgcolor`, that are
   described above.

**`Screen()`**

   Subclass of `TurtleScreen`, with `four methods added`. Calling `Screen()` returns the single screen object.
   If it does not exist yet, it is created. Otherwise the existing one is
   returned.

**`ScrolledCanvas(master)`**

   :param master: a Tkinter widget

   A Tkinter canvas with scrollbars added. *master* is the widget that contains
   it. Used by class `Screen`, which thus automatically provides a
   ScrolledCanvas as playground for the turtles.

**`Shape(type_, data=None)`**

   :param type\_: a string
   :param data: depends on *type_*

   Data structure modeling shapes. *type_* is one of the strings "polygon",
   "image" or "compound". What *data* must be depends on *type_*: for
   "polygon" a tuple of pairs of coordinates, for "image" an image (only used
   internally), and for "compound" `None`, as a compound shape is built up
   using the `addcomponent` method.

   **`addcomponent(poly, fill, outline=None)`**

      :param poly: a tuple of pairs of numbers
      :param fill: a color
      :param outline: a color or `None`

      Add a component to a shape of type "compound". *poly* is a polygon, a
      tuple of pairs of numbers. *fill* is the color the polygon is filled
      with and *outline* is the color of its outline. If *outline* is not
      given, *fill* is used for it as well.

      Example:

```python
>>> poly = ((0,0), (10,-5), (0,10), (-10,-5))
>>> s = Shape("compound")
>>> s.addcomponent(poly, "red", "blue")
>>> # ... add more components and then use register_shape()
```

      See `compoundshapes`.

**`Vec2D(x, y)`**

   A two-dimensional vector class, used as a helper class for implementing
   turtle graphics.  May be useful for turtle graphics programs too.  Derived
   from tuple, so a vector is a tuple!

   Provides (for *a*, *b* vectors, *k* number):

   * `a + b` vector addition
   * `a - b` vector subtraction
   * `a * b` inner product
   * `k * a` and `a * k` multiplication with scalar
   * `abs(a)` absolute value of a
   * `a.rotate(angle)` rotation

### Exceptions

The `turtle` module defines the following exception:

**`TurtleGraphicsError`**

   Raised for invalid arguments or operations.
   For example, a malformed color string:

```python
>>> turtle.color("blau")
Traceback (most recent call last):
    ...
turtle.TurtleGraphicsError: bad color string: blau
```

---
Source: Python documentation, https://docs.python.org/3/library/turtle.html. Licence: PSF License 2, examples 0BSD.
