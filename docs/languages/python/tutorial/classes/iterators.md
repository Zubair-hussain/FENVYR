# Classes: Iterators

By now you have probably noticed that most container objects can be looped over
using a `for` statement:

```python
for element in [1, 2, 3]:
    print(element)
for element in (1, 2, 3):
    print(element)
for key in {'one':1, 'two':2}:
    print(key)
for char in "123":
    print(char)
for line in open("myfile.txt"):
    print(line, end='')
```

This style of access is clear, concise, and convenient.  The use of iterators
pervades and unifies Python.  Behind the scenes, the `for` statement
calls `iter` on the container object.  The function returns an iterator
object that defines the method `iterator.__next__` which accesses
elements in the container one at a time.  When there are no more elements,
`iterator.__next__` raises a `StopIteration` exception which tells the
`for` loop to terminate.  You can call the `iterator.__next__` method
using the `next` built-in function; this example shows how it all works:

```python
>>> s = 'abc'
>>> it = iter(s)
>>> it
<str_iterator object at 0x10c90e650>
>>> next(it)
'a'
>>> next(it)
'b'
>>> next(it)
'c'
>>> next(it)
Traceback (most recent call last):
  File "<stdin>", line 1, in <module>
    next(it)
StopIteration
```

Having seen the mechanics behind the iterator protocol, it is easy to add
iterator behavior to your classes.  Define an `container.__iter__` method which
returns an object with a `iterator.__next__` method.  If the class
defines `__next__`, then `__iter__` can just return `self`:

```python
class Reverse:
    """Iterator for looping over a sequence backwards."""
    def __init__(self, data):
        self.data = data
        self.index = len(data)

    def __iter__(self):
        return self

    def __next__(self):
        if self.index == 0:
            raise StopIteration
        self.index = self.index - 1
        return self.data[self.index]
```

```python
>>> rev = Reverse('spam')
>>> iter(rev)
<__main__.Reverse object at 0x00A1DB50>
>>> for char in rev:
...     print(char)
...
m
a
p
s
```

---
Source: Python documentation, https://docs.python.org/3/tutorial/classes.html. Licence: PSF License 2, examples 0BSD.
