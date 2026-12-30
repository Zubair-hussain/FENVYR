# dataclasses --- Data Classes: Module contents

**`dataclass(*, init=True, repr=True, eq=True, order=False, unsafe_hash=False, frozen=False, match_args=True, kw_only=False, slots=False, weakref_slot=False)`**

   This function is a `decorator` that is used to add generated
   `special methods` to classes, as described below.

   The `@dataclass` decorator examines the class to find
   `field`\s.  A `field` is defined as a class variable that has a
   `type annotation`.  With two
   exceptions described below, nothing in `@dataclass`
   examines the type specified in the variable annotation.

   The order of the fields in all of the generated methods is the
   order in which they appear in the class definition.

   The `@dataclass` decorator will add various "dunder" methods to
   the class, described below.  If any of the added methods already
   exist in the class, the behavior depends on the parameter, as documented
   below. The decorator returns the same class that it is called on; no new
   class is created.

   If `@dataclass` is used just as a simple decorator with no parameters,
   it acts as if it has the default values documented in this
   signature.  That is, these three uses of `@dataclass` are
   equivalent:

```python
@dataclass
class C:
    ...

@dataclass()
class C:
    ...

@dataclass(init=True, repr=True, eq=True, order=False, unsafe_hash=False, frozen=False,
           match_args=True, kw_only=False, slots=False, weakref_slot=False)
class C:
    ...
```

   The parameters to `@dataclass` are:

   - *init*: If true (the default), a `object.__init__` method will be
     generated.

     If the class already defines `__init__`, this parameter is
     ignored.

   - *repr*: If true (the default), a `object.__repr__` method will be
     generated.  The generated repr string will have the class name and
     the name and repr of each field, in the order they are defined in
     the class.  Fields that are marked as being excluded from the repr
     are not included.  For example:
     `InventoryItem(name='widget', unit_price=3.0, quantity_on_hand=10)`.

     If the class already defines `__repr__`, this parameter is
     ignored.

   - *eq*: If true (the default), an `object.__eq__` method will be
     generated.

     This method compares the class by comparing each field in order. Both
     instances in the comparison must be of the identical type.

     If the class already defines `__eq__`, this parameter is ignored.

     Changed in version 3.13
        The generated `__eq__` method now compares each field individually
        (for example, `self.a == other.a and self.b == other.b`), rather than
        comparing tuples of fields as in previous versions.

        This change makes the comparison faster but it may alter results in cases
        where attributes compare equal by identity but not by value (such as
        `float('nan')`).

        In Python 3.12 and earlier, the comparison was performed by creating
        tuples of the fields and comparing them (for example,
        `(self.a, self.b) == (other.a, other.b)`).

   - *order*: If true (the default is `False`), `object.__lt__`,
     `object.__le__`, `object.__gt__`, and `object.__ge__` methods will be
     generated.  These compare the class as if it were a tuple of its
     fields, in order.  Both instances in the comparison must be of the
     identical type.  If *order* is true and *eq* is false, a
     `ValueError` is raised.

     If the class already defines any of `__lt__`,
     `__le__`, `__gt__`, or `__ge__`, then
     `TypeError` is raised.

   - *unsafe_hash*: If true, force `dataclasses` to create a
     `object.__hash__` method, even though it may not be safe to do so.
     Otherwise, generate a `object.__hash__` method according to how
     *eq* and *frozen* are set.
     The default value is `False`.

     `__hash__` is used by built-in `hash`, and when objects are
     added to hashed collections such as dictionaries and sets.  Having a
     `__hash__` implies that instances of the class are immutable.
     Mutability is a complicated property that depends on the programmer's
     intent, the existence and behavior of `__eq__`, and the values of
     the *eq* and *frozen* flags in the `@dataclass` decorator.

     By default, `@dataclass` will not implicitly add a `object.__hash__`
     method unless it is safe to do so.  Neither will it add or change an
     existing explicitly defined `__hash__` method.  Setting the class
     attribute `__hash__ = None` has a specific meaning to Python, as
     described in the `__hash__` documentation.

     If `__hash__` is not explicitly defined, or if it is set to `None`,
     then `@dataclass` *may* add an implicit `__hash__` method.
     Although not recommended, you can force `@dataclass` to create a
     `__hash__` method with `unsafe_hash=True`. This might be the case
     if your class is logically immutable but can still be mutated.
     This is a specialized use case and should be considered carefully.

     Here are the rules governing implicit creation of a `__hash__`
     method.  Note that you cannot both have an explicit `__hash__`
     method in your dataclass and set `unsafe_hash=True`; this will result
     in a `TypeError`.

     If *eq* and *frozen* are both true, by default `@dataclass` will
     generate a `__hash__` method for you.  If *eq* is true and
     *frozen* is false, `__hash__` will be set to `None`, marking it
     unhashable (which it is, since it is mutable).  If *eq* is false,
     `__hash__` will be left untouched meaning the `__hash__`
     method of the superclass will be used (if the superclass is
     `object`, this means it will fall back to id-based hashing).

   - *frozen*: If true (the default is `False`), assigning to fields will
     generate an exception.  This emulates read-only frozen instances.
     See the `discussion` below.

     If `object.__setattr__` or `object.__delattr__` is defined in the class
     and *frozen* is true, then `TypeError` is raised.

   - *match_args*: If true (the default is `True`), the
     `object.__match_args__` tuple will be created from the list of
     non keyword-only parameters to the generated `object.__init__` method (even if
     `__init__` is not generated, see above).  If false, or if
     `__match_args__` is already defined in the class, then
     `__match_args__` will not be generated.

    New in version 3.10

   - *kw_only*: If true (the default value is `False`), then all
     fields will be marked as keyword-only.  If a field is marked as
     keyword-only, then the only effect is that the `object.__init__`
     parameter generated from a keyword-only field must be specified
     with a keyword when `__init__` is called. See the `parameter`
     glossary entry for details.  Also see the
     `KW_ONLY` section.

     Keyword-only fields are not included in `__match_args__`.

    New in version 3.10

   - *slots*: If true (the default is `False`), `object.__slots__` attribute
     will be generated and new class will be returned instead of the original one.
     If `__slots__` is already defined in the class, then `TypeError`
     is raised.

    **Warning:**
       Passing parameters to a base class `object.__init_subclass__`
       when using `slots=True` will result in a `TypeError`.
       Either use `__init_subclass__` with no parameters
       or use default values as a workaround.
       See `91126` for full details.

    New in version 3.10

    Changed in version 3.11
       If a field name is already included in the `__slots__`
       of a base class, it will not be included in the generated `__slots__`
       to prevent `overriding them`.
       Therefore, do not use `__slots__` to retrieve the field names of a
       dataclass. Use `fields` instead.
       To be able to determine inherited slots,
       base class `__slots__` may be any iterable, but *not* an iterator.

   - *weakref_slot*: If true (the default is `False`), add a slot
     named "__weakref__", which is required to make an instance
     `weakref-able`.
     It is an error to specify `weakref_slot=True`
     without also specifying `slots=True`.

    New in version 3.11

   `field`\s may optionally specify a default value, using normal
   Python syntax:

```python
@dataclass
class C:
    a: int       # 'a' has no default value
    b: int = 0   # assign a default value for 'b'
```

   In this example, both `a` and `b` will be included in the added
   `object.__init__` method, which will be defined as:

```python
def __init__(self, a: int, b: int = 0):
```

   `TypeError` will be raised if a field without a default value
   follows a field with a default value.  This is true whether this
   occurs in a single class, or as a result of class inheritance.

**`field(*, default=MISSING, default_factory=MISSING, init=True, repr=True, hash=None, compare=True, metadata=None, kw_only=MISSING, doc=None)`**

   For common and simple use cases, no other functionality is
   required.  There are, however, some dataclass features that
   require additional per-field information.  To satisfy this need for
   additional information, you can replace the default field value
   with a call to the provided `field` function.  For example:

```python
@dataclass
class C:
    mylist: list[int] = field(default_factory=list)

c = C()
c.mylist += [1, 2, 3]
```

   As shown above, the `MISSING` value is a `sentinel` object
   used to detect if some parameters are provided by the user. This sentinel is
   used because `None` is a valid value for some parameters with
   a distinct meaning.  No code should directly use the `MISSING` value.

   The parameters to `field` are:

   - *default*: If provided, this will be the default value for this
     field.  This is needed because the `field` call itself
     replaces the normal position of the default value.

   - *default_factory*: If provided, it must be a zero-argument
     callable that will be called when a default value is needed for
     this field.  Among other purposes, this can be used to specify
     fields with mutable default values, as discussed below.  It is an
     error to specify both *default* and *default_factory*.

   - *init*: If true (the default), this field is included as a
     parameter to the generated `object.__init__` method.

   - *repr*: If true (the default), this field is included in the
     string returned by the generated `object.__repr__` method.

   - *hash*: This can be a bool or `None`.  If true, this field is
     included in the generated `object.__hash__` method.  If false,
     this field is excluded from the generated `object.__hash__`.
     If `None` (the default), use the value of *compare*: this would
     normally be the expected behavior, since a field should be included
     in the hash if it's used for comparisons.  Setting this value to anything
     other than `None` is discouraged.

     One possible reason to set `hash=False` but `compare=True`
     would be if a field is expensive to compute a hash value for,
     that field is needed for equality testing, and there are other
     fields that contribute to the type's hash value.  Even if a field
     is excluded from the hash, it will still be used for comparisons.

   - *compare*: If true (the default), this field is included in the
     generated equality and comparison methods (`object.__eq__`,
     `object.__gt__`, et al.).

   - *metadata*: This can be a mapping or `None`. `None` is treated as
     an empty dict.  This value is wrapped in
     `types.MappingProxyType` to make it read-only, and exposed
     on the `Field` object. It is not used at all by Data
     Classes, and is provided as a third-party extension mechanism.
     Multiple third-parties can each have their own key, to use as a
     namespace in the metadata.

   - *kw_only*: If true, this field will be marked as keyword-only.
     This is used when the generated `object.__init__` method's
     parameters are computed.

     Keyword-only fields are also not included in `__match_args__`.

    New in version 3.10

   - *doc*: optional docstring for this field.

    New in version 3.14

   If the default value of a field is specified by a call to
   `field`, then the class attribute for this field will be
   replaced by the specified *default* value.  If *default* is not
   provided, then the class attribute will be deleted.  The intent is
   that after the `dataclass` decorator runs, the class
   attributes will all contain the default values for the fields, just
   as if the default value itself were specified.  For example,
   after:

```python
@dataclass
class C:
    x: int
    y: int = field(repr=False)
    z: int = field(repr=False, default=10)
    t: int = 20
```

   The class attribute `C.z` will be `10`, the class attribute
   `C.t` will be `20`, and the class attributes `C.x` and
   `C.y` will not be set.

   Changed in version 3.15
      If *metadata* is `None`, use an empty `frozendict`, instead
      of a `types.MappingProxyType` of an empty `dict`.

**`Field`**

   `Field` objects describe each defined field. These objects
   are created internally, and are returned by the `fields`
   module-level method (see below).  Users should never instantiate a
   `Field` object directly.  Its documented attributes are:

   - `name`: The name of the field.
   - `type`: The type of the field.
   - `default`, `default_factory`, `init`, `repr`, `hash`,
     `compare`, `metadata`, and `kw_only` have the identical
     meaning and values as they do in the `field` function.

   Other attributes may exist, but they are private and must not be
   inspected or relied on.

**`InitVar`**

   `InitVar[T]` type annotations describe variables that are `init-only`. Fields annotated with `InitVar`
   are considered pseudo-fields, and thus are neither returned by the
   `fields` function nor used in any way except adding them as
   parameters to `object.__init__` and an optional
   `__post_init__`.

**`fields(class_or_instance)`**

   Returns a tuple of `Field` objects that define the fields for this
   dataclass.  Accepts either a dataclass, or an instance of a dataclass.
   Raises `TypeError` if not passed a dataclass or instance of one.
   Does not return pseudo-fields which are `ClassVar` or `InitVar`.

**`asdict(obj, *, dict_factory=dict)`**

   Converts the dataclass *obj* to a dict (by using the
   factory function *dict_factory*).  Each dataclass is converted
   to a dict of its fields, as `name: value` pairs.  dataclasses, dicts,
   frozendicts, lists, and tuples are recursed into.  Other objects are copied
   with `copy.deepcopy`.

   Example of using `asdict` on nested dataclasses:

```python
@dataclass
class Point:
     x: int
     y: int

@dataclass
class C:
     mylist: list[Point]

p = Point(10, 20)
assert asdict(p) == {'x': 10, 'y': 20}

c = C([Point(0, 0), Point(10, 4)])
assert asdict(c) == {'mylist': [{'x': 0, 'y': 0}, {'x': 10, 'y': 4}]}
```

   To create a shallow copy, the following workaround may be used:

```python
{field.name: getattr(obj, field.name) for field in fields(obj)}
```

   `asdict` raises `TypeError` if *obj* is not a dataclass
   instance.

**`astuple(obj, *, tuple_factory=tuple)`**

   Converts the dataclass *obj* to a tuple (by using the
   factory function *tuple_factory*).  Each dataclass is converted
   to a tuple of its field values.  dataclasses, dicts, frozendicts, lists,
   and tuples are recursed into. Other objects are copied with
   `copy.deepcopy`.

   Continuing from the previous example:

```python
assert astuple(p) == (10, 20)
assert astuple(c) == ([(0, 0), (10, 4)],)
```

   To create a shallow copy, the following workaround may be used:

```python
tuple(getattr(obj, field.name) for field in dataclasses.fields(obj))
```

   `astuple` raises `TypeError` if *obj* is not a dataclass
   instance.

**`make_dataclass(cls_name, fields, *, bases=(), namespace=None, init=True, repr=True, eq=True, order=False, unsafe_hash=False, frozen=False, match_args=True, kw_only=False, slots=False, weakref_slot=False, module=None, qualname=None, decorator=dataclass)`**

   Creates a new dataclass with name *cls_name*, fields as defined
   in *fields*, base classes as given in *bases*, and initialized
   with a namespace as given in *namespace*.  *fields* is an
   iterable whose elements are each either `name`, `(name, type)`,
   or `(name, type, Field)`.  If just `name` is supplied,
   `typing.Any` is used for `type`.  The values of *init*,
   *repr*, *eq*, *order*, *unsafe_hash*, *frozen*,
   *match_args*, *kw_only*, *slots*, and *weakref_slot* have
   the same meaning as they do in `dataclass`.

   If *module* is defined, the `__module__` attribute
   of the dataclass is set to that value.
   By default, it is set to the module name of the caller.

   If *qualname* is defined, the `type.__qualname__` attribute of the dataclass
   is set to that value. By default, it is set to the value passed to *cls_name*.

   The *decorator* parameter is a callable that will be used to create the dataclass.
   It should take the class object as a first argument and the same keyword arguments
   as `dataclass`. By default, the `dataclass`
   function is used.

   This function is not strictly required, because any Python
   mechanism for creating a new class with `object.__annotations__` can
   then apply the `dataclass` function to convert that class to
   a dataclass.  This function is provided as a convenience.  For
   example:

```python
C = make_dataclass('C',
                   [('x', int),
                     'y',
                    ('z', int, field(default=5))],
                   namespace={'add_one': lambda self: self.x + 1})
```

   Is equivalent to:

```python
@dataclass
class C:
    x: int
    y: 'typing.Any'
    z: int = 5

    def add_one(self):
        return self.x + 1
```

   New in version 3.14
      Added the *decorator* parameter.
   New in version 3.16
      Added the *qualname* parameter.

**`replace(obj, /, **changes)`**

   Creates a new object of the same type as *obj*, replacing
   fields with values from *changes*.  If *obj* is not a Data
   Class, raises `TypeError`.  If keys in *changes* are not
   field names of the given dataclass, raises `TypeError`.

   The newly returned object is created by calling the `object.__init__`
   method of the dataclass.  This ensures that
   `__post_init__`, if present, is also called.

   Init-only variables without default values, if any exist, must be
   specified on the call to `replace` so that they can be passed to
   `__init__` and `__post_init__`.

   It is an error for *changes* to contain any fields that are
   defined as having `init=False`.  A `ValueError` will be raised
   in this case.

   Be forewarned about how `init=False` fields work during a call to
   `replace`.  They are not copied from the source object, but
   rather are initialized in `__post_init__`, if they're
   initialized at all.  It is expected that `init=False` fields will
   be rarely and judiciously used.  If they are used, it might be wise
   to have alternate class constructors, or perhaps a custom
   `replace` (or similarly named) method which handles instance
   copying.

   Dataclass instances are also supported by generic function `copy.replace`.

**`is_dataclass(obj)`**

   Return `True` if its parameter is a dataclass (including subclasses of a
   dataclass, but not including `generic aliases`)
   or an instance of one, otherwise return `False`.

   If you need to know if a class is an instance of a dataclass (and
   not a dataclass itself), then add a further check for ``not
   isinstance(obj, type)``:

```python
def is_dataclass_instance(obj):
    return is_dataclass(obj) and not isinstance(obj, type)
```

**`MISSING`**

   A `sentinel` object signifying a missing default or *default_factory*.

   Changed in version 3.15
      `MISSING` is now a `sentinel` object.

**`KW_ONLY`**

   A `sentinel` object used as a type annotation.  Any fields after a
   pseudo-field with the type of `KW_ONLY` are marked as
   keyword-only fields.  Note that a pseudo-field of type
   `KW_ONLY is otherwise completely ignored.  This includes the
   name of such a field.  By convention, a name of ` is used for a
   `KW_ONLY` field.  Keyword-only fields signify
   `object.__init__` parameters that must be specified as keywords when
   the class is instantiated.

   In this example, the fields `y` and `z` will be marked as keyword-only fields:

```python
@dataclass
class Point:
    x: float
    _: KW_ONLY
    y: float
    z: float

p = Point(0, y=1.5, z=2.0)
```

   In a single dataclass, it is an error to specify more than one
   field whose type is `KW_ONLY`.

   New in version 3.10

   Changed in version 3.15
      `KW_ONLY` is now a `sentinel` object.

**`FrozenInstanceError`**

   Raised when an implicitly defined `object.__setattr__` or
   `object.__delattr__` is called on a dataclass which was defined with
   `frozen=True`. It is a subclass of `AttributeError`.

---
Source: Python documentation, https://docs.python.org/3/library/dataclasses.html. Licence: PSF License 2, examples 0BSD.
