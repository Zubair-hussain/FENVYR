# turtle --- Turtle graphics

**`turtle`**

**Source code:** `Lib/turtle.py`

   :skipif: _tkinter is None

   from turtle import *
   turtle = Turtle()

   :skipif: _tkinter is None

   import os
   os.remove("my_drawing.ps")
   # Destroy the turtle window after tests are complete
   # Imported via star import in testsetup
   bye()

--------------

   Turtle can draw intricate shapes using programs that repeat simple
   moves.

Imagine a robotic turtle starting at (0, 0) in the x-y plane.
After an `import turtle`, give it the command `turtle.forward(15)`, and it
moves (on-screen!) 15 pixels in the direction it is facing, drawing a line as
it moves. Give it the command `turtle.right(25)`, and it rotates in-place 25
degrees clockwise.

Turtle graphics is an implementation of [the drawing tools introduced in Logo](https://en.wikipedia.org/wiki/Turtle_(robot)) in 1967. It was created as an
educational tool, and its instant, visible feedback makes it an effective way
for learners to encounter programming concepts. It is also a convenient way to
produce simple graphical output without bringing in external libraries.

This document includes four main sections:

* `turtle-tutorial` teaches the basics of turtle drawing.
* `turtle-reference` describes the functions, methods and classes this
  module defines.
* `turtle-howtos` detail how to handle specific tasks.
* `turtle-explanation` provides background on the object-oriented
  interface.

**Note:**

   Turtle graphics requires the `tkinter` `optional module`.
   The python.org installers for Windows and macOS include it, but some
   Linux distributions and other platforms may package it separately. If
   `import turtle` fails with an error mentioning `_tkinter`, look for
   documentation from your distributor (that is, whoever provided Python to you).
   Check this in advance if you're planning to use turtle graphics with a learner.

---
Source: Python documentation, https://docs.python.org/3/library/turtle.html. Licence: PSF License 2, examples 0BSD.
