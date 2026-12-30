# Extending/Embedding FAQ: Can I create my own functions in C++?

Yes, using the C compatibility features found in C++.  Place ``extern "C" {
... }` around the Python include files and put `extern "C"`` before each
function that is going to be called by the Python interpreter.  Global or static
C++ objects with constructors are probably not a good idea.

---
Source: Python documentation, https://docs.python.org/3/faq/extending.html. Licence: PSF License 2, examples 0BSD.
