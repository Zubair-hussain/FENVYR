# collections --- Container datatypes: UserDict objects

The class, `UserDict` acts as a wrapper around dictionary objects.
The need for this class has been partially supplanted by the ability to
subclass directly from `dict`; however, this class can be easier
to work with because the underlying dictionary is accessible as an
attribute.

**`UserDict(**kwargs)`**

           UserDict(mapping, /, **kwargs)
           UserDict(iterable, /, **kwargs)

    Class that simulates a dictionary.  The instance's contents are kept in a
    regular dictionary, which is accessible via the `data` attribute of
    `UserDict` instances.  If arguments are provided, they are used to
    initialize `data`, like a regular dictionary.

    In addition to supporting the methods and operations of mappings,
    `UserDict` instances provide the following attribute:

    **`data`**

        A real dictionary used to store the contents of the `UserDict`
        class.

    `UserDict` instances also override the following method:

    **`popitem`**

        Remove and return a `(key, value)` pair from the wrapped dictionary. Pairs are
        returned in the same order as `data.popitem()`. (For the default
        `dict.popitem`, this order is `LIFO (last-in, first-out)`.) If the
        dictionary is empty, raises a `KeyError`.

---
Source: Python documentation, https://docs.python.org/3/library/collections.html. Licence: PSF License 2, examples 0BSD.
