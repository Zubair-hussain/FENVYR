# Extending/Embedding FAQ: I added a module using the Setup file and the make fails; why?

Setup must end in a newline, if there is no newline there, the build process
fails.  (Fixing this requires some ugly shell script hackery, and this bug is so
minor that it doesn't seem worth the effort.)

---
Source: Python documentation, https://docs.python.org/3/faq/extending.html. Licence: PSF License 2, examples 0BSD.
