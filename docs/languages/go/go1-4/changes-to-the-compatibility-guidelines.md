# Introduction to Go 1.4: Changes to the compatibility guidelines

The [`unsafe`](/pkg/unsafe/) package allows one
to defeat Go's type system by exploiting internal details of the implementation
or machine representation of data.
It was never explicitly specified what use of `unsafe` meant
with respect to compatibility as specified in the
[Go compatibility guidelines](go1compat.html).
The answer, of course, is that we can make no promise of compatibility
for code that does unsafe things.

We have clarified this situation in the documentation included in the release.
The [Go compatibility guidelines](go1compat.html) and the
docs for the [`unsafe`](/pkg/unsafe/) package
are now explicit that unsafe code is not guaranteed to remain compatible.

_Updating_: Nothing technical has changed; this is just a clarification
of the documentation.

---
Source: The Go project, https://go.dev/doc/go1.4. Licence: BSD 3-Clause, text CC BY 4.0.
