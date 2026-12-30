# Programming FAQ: Objects

### What is a class?

A class is the particular object type created by executing a class statement.
Class objects are used as templates to create instance objects, which embody
both the data (attributes) and code (methods) specific to a datatype.

A class can be based on one or more other classes, called its base class(es). It
then inherits the attributes and methods of its base classes. This allows an
object model to be successively refined by inheritance.  You might have a
generic `Mailbox` class that provides basic accessor methods for a mailbox,
and subclasses such as `MboxMailbox`, `MaildirMailbox`, `OutlookMailbox`
that handle various specific mailbox formats.

### What is a method?

A method is a function on some object `x` that you normally call as
`x.name(arguments...)`.  Methods are defined as functions inside the class
definition:

```python
class C:
    def meth(self, arg):
        return arg * 2 + self.attribute
```

### What is self?

Self is merely a conventional name for the first argument of a method.  A method
defined as `meth(self, a, b, c)` should be called as `x.meth(a, b, c)` for
some instance `x` of the class in which the definition occurs; the called
method will think it is called as `meth(x, a, b, c)`.

See also `why-self`.

### How do I check if an object is an instance of a given class or of a subclass of it?

Use the built-in function `isinstance(obj, cls)`.  You can
check if an object
is an instance of any of a number of classes by providing a tuple instead of a
single class, for example, `isinstance(obj, (class1, class2, ...))`, and can also
check whether an object is one of Python's built-in types, for example,
`isinstance(obj, str)` or `isinstance(obj, (int, float, complex))`.

Note that `isinstance` also checks for virtual inheritance from an
`abstract base class`.  So, the test will return `True` for a
registered class even if hasn't directly or indirectly inherited from it.  To
test for "true inheritance", scan the `method resolution order` (MRO) of
the class:

```python
from collections.abc import Mapping

class P:
     pass

class C(P):
    pass

Mapping.register(P)
```

```python
>>> c = C()
>>> isinstance(c, C)        # direct
True
>>> isinstance(c, P)        # indirect
True
>>> isinstance(c, Mapping)  # virtual
True

# Actual inheritance chain
>>> type(c).__mro__
(<class 'C'>, <class 'P'>, <class 'object'>)

# Test for "true inheritance"
>>> Mapping in type(c).__mro__
False
```

Note that most programs do not use `isinstance` on user-defined classes
very often.  If you are developing the classes yourself, a more proper
object-oriented style is to define methods on the classes that encapsulate a
particular behaviour, instead of checking the object's class and doing a
different thing based on what class it is.  For example, if you have a function
that does something:

```python
def search(obj):
    if isinstance(obj, Mailbox):
        ...  # code to search a mailbox
    elif isinstance(obj, Document):
        ...  # code to search a document
    elif ...
```

A better approach is to define a `search()` method on all the classes and just
call it:

```python
class Mailbox:
    def search(self):
        ...  # code to search a mailbox

class Document:
    def search(self):
        ...  # code to search a document

obj.search()
```

### What is delegation?

Delegation is an object-oriented technique (also called a design pattern).
Let's say you have an object `x` and want to change the behaviour of just one
of its methods.  You can create a new class that provides a new implementation
of the method you're interested in changing and delegates all other methods to
the corresponding method of `x`.

Python programmers can easily implement delegation.  For example, the following
class implements a class that behaves like a file but converts all written data
to uppercase:

```python
class UpperOut:

    def __init__(self, outfile):
        self._outfile = outfile

    def write(self, s):
        self._outfile.write(s.upper())

    def __getattr__(self, name):
        return getattr(self._outfile, name)
```

Here the `UpperOut` class redefines the `write()` method to convert the
argument string to uppercase before calling the underlying
`self._outfile.write()` method.  All other methods are delegated to the
underlying `self._outfile` object.  The delegation is accomplished via the
`object.__getattr__` method; consult `the language reference`
for more information about controlling attribute access.

Note that for more general cases delegation can get trickier. When attributes
must be set as well as retrieved, the class must define a `object.__setattr__`
method too, and it must do so carefully.  The basic implementation of
`__setattr__` is roughly equivalent to the following:

```python
class X:
    ...
    def __setattr__(self, name, value):
        self.__dict__[name] = value
    ...
```

Many `object.__setattr__` implementations call `object.__setattr__` to set
an attribute on self without causing infinite recursion:

```python
class X:
    def __setattr__(self, name, value):
        # Custom logic here...
        object.__setattr__(self, name, value)
```

Alternatively, it is possible to set attributes by inserting
entries into `self.__dict__` directly.

### How do I call a method defined in a base class from a derived class that extends it?

Use the built-in `super` function:

```python
class Derived(Base):
    def meth(self):
        super().meth()  # calls Base.meth
```

In the example, `super` will automatically determine the instance from
which it was called (the `self` value), look up the `method resolution
order` (MRO) with `type(self).__mro__`, and return a proxy that searches for
methods starting with the next class after `Derived` in the MRO: `Base`.

### How can I organize my code to make it easier to change the base class?

You could assign the base class to an alias and derive from the alias.  Then all
you have to change is the value assigned to the alias.  Incidentally, this trick
is also handy if you want to decide dynamically (such as depending on availability
of resources) which base class to use.  Example:

```python
class Base:
    ...

BaseAlias = Base

class Derived(BaseAlias):
    ...
```

### How do I create static class data and static class methods?

Both static data and static methods (in the sense of C++ or Java) are supported
in Python.

For static data, simply define a class attribute.  To assign a new value to the
attribute, you have to explicitly use the class name in the assignment:

```python
class C:
    count = 0   # number of times C.__init__ called

    def __init__(self):
        C.count = C.count + 1

    def getcount(self):
        return C.count  # or return self.count
```

`c.count` also refers to `C.count` for any `c` such that ``isinstance(c,
C)` holds, unless overridden by `c`` itself or by some class on the base-class
search path from `c.__class__` back to `C`.

Caution: within a method of C, an assignment like `self.count = 42` creates a
new and unrelated attribute named "count" in `self`'s own dict.  Rebinding of a
class-static data name must always specify the class whether inside a method or
not:

```python
C.count = 314
```

Static methods are possible:

```python
class C:
    @staticmethod
    def static(arg1, arg2, arg3):
        # No 'self' parameter!
        ...
```

However, a far more straightforward way to get the effect of a static method is
via a simple module-level function:

```python
def getcount():
    return C.count
```

If your code is structured so as to define one class (or tightly related class
hierarchy) per module, this supplies the desired encapsulation.

### How can I overload constructors (or methods) in Python?

This answer actually applies to all methods, but the question usually comes up
first in the context of constructors.

In C++ you'd write:

```c++
class C {
    C() { cout << "No arguments\n"; }
    C(int i) { cout << "Argument is " << i << "\n"; }
}
```

In Python you have to write a single constructor that catches all cases using
default arguments.  For example:

```python
class C:
    def __init__(self, i=None):
        if i is None:
            print("No arguments")
        else:
            print("Argument is", i)
```

This is not entirely equivalent, but close enough in practice.

You could also try a variable-length argument list, for example:

```python
def __init__(self, *args):
    ...
```

The same approach works for all method definitions.

### I try to use __spam and I get an error about _SomeClassName__spam.

Variable names with double leading underscores are "mangled" to provide a simple
but effective way to define class private variables.  Any identifier of the form
`__spam` (at least two leading underscores, at most one trailing underscore)
is textually replaced with `_classname__spam`, where `classname` is the
current class name with any leading underscores stripped.

The identifier can be used unchanged within the class, but to access it outside
the class, the mangled name must be used:

```python
class A:
    def __one(self):
        return 1
    def two(self):
        return 2 * self.__one()

class B(A):
    def three(self):
        return 3 * self._A__one()

four = 4 * A()._A__one()
```

In particular, this does not guarantee privacy since an outside user can still
deliberately access the private attribute; many Python programmers never bother
to use private variable names at all.

**See also:**

   The `private name mangling specifications`
   for details and special cases.

### My class defines __del__ but it is not called when I delete the object.

There are several possible reasons for this.

The `del` statement does not necessarily call `object.__del__` -- it simply
decrements the object's reference count, and if this reaches zero
`__del__` is called.

If your data structures contain circular links (for example, a tree where each child has
a parent reference and each parent has a list of children) the reference counts
will never go back to zero.  Once in a while Python runs an algorithm to detect
such cycles, but the garbage collector might run some time after the last
reference to your data structure vanishes, so your `__del__` method may be
called at an inconvenient and random time. This is inconvenient if you're trying
to reproduce a problem. Worse, the order in which object's `__del__`
methods are executed is arbitrary.  You can run `gc.collect` to force a
collection, but there *are* pathological cases where objects will never be
collected.

Despite the cycle collector, it's still a good idea to define an explicit
`close()` method on objects to be called whenever you're done with them.  The
`close()` method can then remove attributes that refer to subobjects.  Don't
call `__del__` directly -- `__del__` should call `close()` and
`close()` should make sure that it can be called more than once for the same
object.

Another way to avoid cyclical references is to use the `weakref` module,
which allows you to point to objects without incrementing their reference count.
Tree data structures, for instance, should use weak references for their parent
and sibling references (if they need them!).

   If the object has ever been a local variable in a function that caught an
   expression in an except clause, chances are that a reference to the object
   still exists in that function's stack frame as contained in the stack trace.
   Normally, calling `sys.exc_clear` will take care of this by clearing
   the last recorded exception.

Finally, if your `__del__` method raises an exception, a warning message
is printed to `sys.stderr`.

### How do I get a list of all instances of a given class?

Python does not keep track of all instances of a class (or of a built-in type).
You can program the class's constructor to keep track of all instances by
keeping a list of weak references to each instance.

### Why does the result of `id()` appear to be not unique?

The `id` builtin returns an integer that is guaranteed to be unique during
the lifetime of the object.  In CPython, this is the object's memory address.
The first temporary list below can be freed before the second is created,
so CPython may reuse its address:

>>> id([1]) == id([2])  # doctest: +SKIP
True

If you keep both lists alive, their IDs must differ:

>>> a, b = [1], [2]
>>> id(a) == id(b)
False

### When can I rely on identity tests with the *is* operator?

The `is` operator tests for object identity.  The test `a is b` is
equivalent to `id(a) == id(b)`.

The most important property of an identity test is that an object is always
identical to itself, `a is a` always returns `True`.  Identity tests are
usually faster than equality tests.  And unlike equality tests, identity tests
are guaranteed to return a boolean `True` or `False`.

However, identity tests can *only* be substituted for equality tests when
object identity is assured.  Generally, there are three circumstances where
identity is guaranteed:

1) Assignments create new names but do not change object identity.  After the
   assignment `new = old`, it is guaranteed that `new is old`.

2) Putting an object in a container that stores object references does not
   change object identity.  After the list assignment `s[0] = x`, it is
   guaranteed that `s[0] is x`.

3) If an object is a singleton, it means that only one instance of that object
   can exist.  After the assignments `a = None` and `b = None`, it is
   guaranteed that `a is b` because `None` is a singleton.

In most other circumstances, identity tests are inadvisable and equality tests
are preferred.  In particular, identity tests should not be used to check
constants such as `int` and `str` which aren't guaranteed to be
singletons:

```python
>>> a = 10_000_000
>>> b = 5_000_000
>>> c = b + 5_000_000
>>> a is c
False

>>> a = 'Python'
>>> b = 'Py'
>>> c = b + 'thon'
>>> a is c
False
```

Likewise, new instances of mutable containers are never identical:

```python
>>> a = []
>>> b = []
>>> a is b
False
```

In the standard library code, you will see several common patterns for
correctly using identity tests:

1) As recommended by `8`, an identity test is the preferred way to check
   for `None`.  This reads like plain English in code and avoids confusion
   with other objects that may have boolean values that evaluate to false.

2) Detecting optional arguments can be tricky when `None` is a valid input
   value.  In those situations, you can create a singleton sentinel object
   guaranteed to be distinct from other objects.  For example, here is how
   to implement a method that behaves like `dict.pop`:

```python
_sentinel = sentinel('_sentinel')

def pop(self, key, default=_sentinel):
    if key in self:
        value = self[key]
        del self[key]
        return value
    if default is _sentinel:
        raise KeyError(key)
    return default
```

3) Container implementations sometimes need to augment equality tests with
   identity tests.  This prevents the code from being confused by objects
   such as `float('NaN')` that are not equal to themselves.

For example, here is the implementation of
`collections.abc.Sequence.__contains__`:

```python
def __contains__(self, value):
    for v in self:
        if v is value or v == value:
            return True
    return False
```

### How can a subclass control what data is stored in an immutable instance?

When subclassing an immutable type, override the `object.__new__` method
instead of the `object.__init__` method.  The latter only runs *after* an
instance is created, which is too late to alter data in an immutable
instance.

All of these immutable classes have a different signature than their
parent class:

```python
import datetime as dt

class FirstOfMonthDate(dt.date):
    "Always choose the first day of the month"
    def __new__(cls, year, month, day):
        return super().__new__(cls, year, month, 1)

class NamedInt(int):
    "Allow text names for some numbers"
    xlat = {'zero': 0, 'one': 1, 'ten': 10}
    def __new__(cls, value):
        value = cls.xlat.get(value, value)
        return super().__new__(cls, value)

class TitleStr(str):
    "Convert str to name suitable for a URL path"
    def __new__(cls, s):
        s = s.lower().replace(' ', '-')
        s = ''.join([c for c in s if c.isalnum() or c == '-'])
        return super().__new__(cls, s)
```

The classes can be used like this:

```python
>>> FirstOfMonthDate(2012, 2, 14)
FirstOfMonthDate(2012, 2, 1)
>>> NamedInt('ten')
10
>>> NamedInt(20)
20
>>> TitleStr('Blog: Why Python Rocks')
'blog-why-python-rocks'
```

### How do I cache method calls?

The two principal tools for caching methods are
`functools.cached_property` and `functools.lru_cache`.  The
former stores results at the instance level and the latter at the class
level.

The `cached_property` approach only works with methods that do not take
any arguments.  It does not create a reference to the instance.  The
cached method result will be kept only as long as the instance is alive.

The advantage is that when an instance is no longer used, the cached
method result will be released right away.  The disadvantage is that if
instances accumulate, so too will the accumulated method results.  They
can grow without bound.

The `lru_cache` approach works with methods that have `hashable`
arguments.  It creates a reference to the instance unless special
efforts are made to pass in weak references.

The advantage of the least recently used algorithm is that the cache is
bounded by the specified *maxsize*.  The disadvantage is that instances
are kept alive until they age out of the cache or until the cache is
cleared.

This example shows the various techniques:

```python
class Weather:
    "Lookup weather information on a government website"

    def __init__(self, station_id):
        self._station_id = station_id
        # The _station_id is private and immutable

    def current_temperature(self):
        "Latest hourly observation"
        # Do not cache this because old results
        # can be out of date.

    @cached_property
    def location(self):
        "Return the longitude/latitude coordinates of the station"
        # Result only depends on the station_id

    @lru_cache(maxsize=20)
    def historic_rainfall(self, date, units='mm'):
        "Rainfall on a given date"
        # Depends on the station_id, date, and units.
```

The above example assumes that the *station_id* never changes.  If the
relevant instance attributes are mutable, the `cached_property` approach
can't be made to work because it cannot detect changes to the
attributes.

---
Source: Python documentation, https://docs.python.org/3/faq/programming.html. Licence: PSF License 2, examples 0BSD.
