# Functional programming guide: References

### General

**Structure and Interpretation of Computer Programs**, by Harold Abelson and
Gerald Jay Sussman with Julie Sussman.  The book can be found at
https://mitpress.mit.edu/sicp.  In this classic textbook of computer science,
chapters 2 and 3 discuss the use of sequences and streams to organize the data
flow inside a program.  The book uses Scheme for its examples, but many of the
design approaches described in these chapters are applicable to functional-style
Python code.

https://defmacro.org/2006/06/19/fp.html: A general introduction to functional
programming that uses Java examples and has a lengthy historical introduction.

https://en.wikipedia.org/wiki/Functional_programming: General Wikipedia entry
describing functional programming.

https://en.wikipedia.org/wiki/Coroutine: Entry for coroutines.

https://en.wikipedia.org/wiki/Partial_application: Entry for the concept of partial function application.

https://en.wikipedia.org/wiki/Currying: Entry for the concept of currying.

### Python-specific

https://gnosis.cx/TPiP/: The first chapter of David Mertz's book
`Text Processing in Python` discusses functional programming
for text processing, in the section titled "Utilizing Higher-Order Functions in
Text Processing".

Mertz also wrote a 3-part series of articles on functional programming
for IBM's DeveloperWorks site; see
[part 1](https://web.archive.org/web/20211006103639/https://developer.ibm.com/articles/l-prog/),
[part 2](https://web.archive.org/web/20211205224606/https://developer.ibm.com/tutorials/l-prog2/), and
[part 3](https://web.archive.org/web/20211127083846/https://developer.ibm.com/tutorials/l-prog3/).

### Python documentation

Documentation for the `itertools` module.

Documentation for the `functools` module.

Documentation for the `operator` module.

`289`: "Generator Expressions"

`342`: "Coroutines via Enhanced Generators" describes the new generator
features in Python 2.5.

    Handy little function for printing part of an iterator -- used
    while writing this document.

    import itertools
    def print_iter(it):
         slice = itertools.islice(it, 10)
         for elem in slice[:-1]:
             sys.stdout.write(str(elem))
             sys.stdout.write(', ')
        print(elem[-1])

---
Source: Python documentation, https://docs.python.org/3/howto/functional.html. Licence: PSF License 2, examples 0BSD.
