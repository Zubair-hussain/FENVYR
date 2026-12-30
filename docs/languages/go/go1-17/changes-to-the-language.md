# Introduction to Go 1.17: Changes to the language

Go 1.17 includes three small enhancements to the language.

  -
    [Conversions
    from slice to array pointer](/ref/spec#Conversions_from_slice_to_array_pointer): An expression `s` of
    type `[]T` may now be converted to array pointer type
    `*[N]T`. If `a` is the result of such a
    conversion, then corresponding indices that are in range refer to
    the same underlying elements: `&a[i] == &s[i]`
    for `0 <= i < N`. The conversion panics if
    `len(s)` is less than `N`.
  -
    [`unsafe.Add`](/pkg/unsafe#Add):
    `unsafe.Add(ptr, len)` adds `len`
    to `ptr` and returns the updated pointer
    `unsafe.Pointer(uintptr(ptr) + uintptr(len))`.
  -
    [`unsafe.Slice`](/pkg/unsafe#Slice):
    For expression `ptr` of type `*T`,
    `unsafe.Slice(ptr, len)` returns a slice of
    type `[]T` whose underlying array starts
    at `ptr` and whose length and capacity
    are `len`.

The package unsafe enhancements were added to simplify writing code that conforms
to `unsafe.Pointer`'s [safety
rules](/pkg/unsafe/#Pointer), but the rules remain unchanged. In particular, existing
programs that correctly use `unsafe.Pointer` remain
valid, and new programs must still follow the rules when
using `unsafe.Add` or `unsafe.Slice`.

Note that the new conversion from slice to array pointer is the
first case in which a type conversion can panic at run time.
Analysis tools that assume type conversions can never panic
should be updated to consider this possibility.

---
Source: The Go project, https://go.dev/doc/go1.17. Licence: BSD 3-Clause, text CC BY 4.0.
