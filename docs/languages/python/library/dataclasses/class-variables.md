# dataclasses --- Data Classes: Class variables

One of the few places where `dataclass` actually inspects the type
of a field is to determine if a field is a class variable as defined
in `526`.  It does this by checking if the type of the field is
`typing.ClassVar`.  If a field is a `ClassVar`, it is excluded
from consideration as a field and is ignored by the dataclass
mechanisms.  Such `ClassVar` pseudo-fields are not returned by the
module-level `fields` function.

---
Source: Python documentation, https://docs.python.org/3/library/dataclasses.html. Licence: PSF License 2, examples 0BSD.
