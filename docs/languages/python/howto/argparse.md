# Argparse tutorial

This tutorial is intended to be a gentle introduction to `argparse`, the
recommended command-line parsing module in the Python standard library.

**Note:**

   The standard library includes two other libraries directly related
   to command-line parameter processing: the lower level `optparse`
   module (which may require more code to configure for a given application,
   but also allows an application to request behaviors that `argparse`
   doesn't support), and the very low level `getopt` (which specifically
   serves as an equivalent to the `getopt` family of functions
   available to C programmers).
   While neither of those modules is covered directly in this guide, many of
   the core concepts in `argparse` first originated in `optparse`, so
   some aspects of this tutorial will also be relevant to `optparse` users.

---
Source: Python documentation, https://docs.python.org/3/howto/argparse.html. Licence: PSF License 2, examples 0BSD.
