# Defining Extension Types: Assorted Topics

This section aims to give a quick fly-by on the various type methods you can
implement and what they do.

Here is the definition of `PyTypeObject`, with some fields only used in
`debug builds` omitted:

Now that's a *lot* of methods.  Don't worry too much though -- if you have
a type you want to define, the chances are very good that you will only
implement a handful of these.

As you probably expect by now, we're going to go over this and give more
information about the various handlers.  We won't go in the order they are
defined in the structure, because there is a lot of historical baggage that
impacts the ordering of the fields.  It's often easiest to find an example
that includes the fields you need and then change the values to suit your new
type.

```python
const char *tp_name; /* For printing */
```

The name of the type -- as mentioned in the previous chapter, this will appear in
various places, almost entirely for diagnostic purposes. Try to choose something
that will be helpful in such a situation!

```python
Py_ssize_t tp_basicsize, tp_itemsize; /* For allocation */
```

These fields tell the runtime how much memory to allocate when new objects of
this type are created.  Python has some built-in support for variable length
structures (think: strings, tuples) which is where the `PyTypeObject.tp_itemsize` field
comes in.  This will be dealt with later.

```python
const char *tp_doc;
```

Here you can put a string (or its address) that you want returned when the
Python script references `obj.__doc__` to retrieve the doc string.

Now we come to the basic type methods -- the ones most extension types will
implement.

---
Source: Python documentation, https://docs.python.org/3/extending/newtypes.html. Licence: PSF License 2, examples 0BSD.
