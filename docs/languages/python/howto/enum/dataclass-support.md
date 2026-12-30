# Enum guide: Dataclass support

When inheriting from a `dataclasses.dataclass`,
the `Enum.__repr__` omits the inherited class' name.  For example:

```python
>>> from dataclasses import dataclass, field
>>> @dataclass
... class CreatureDataMixin:
...     size: str
...     legs: int
...     tail: bool = field(repr=False, default=True)
...
>>> class Creature(CreatureDataMixin, Enum):
...     BEETLE = 'small', 6
...     DOG = 'medium', 4
...
>>> Creature.DOG
<Creature.DOG: size='medium', legs=4>
```

Use the `dataclasses.dataclass` argument `repr=False`
to use the standard `repr`.

Changed in version 3.12
   Only the dataclass fields are shown in the value area, not the dataclass'
   name.

**Note:**

   Adding `dataclasses.dataclass` decorator to `Enum`
   and its subclasses is not supported. It will not raise any errors,
   but it will produce very strange results at runtime, such as members
   being equal to each other:

```python
>>> @dataclass               # don't do this: it does not make any sense
... class Color(Enum):
...    RED = 1
...    BLUE = 2
...
>>> Color.RED is Color.BLUE
False
>>> Color.RED == Color.BLUE  # problem is here: they should not be equal
True
```

---
Source: Python documentation, https://docs.python.org/3/howto/enum.html. Licence: PSF License 2, examples 0BSD.
