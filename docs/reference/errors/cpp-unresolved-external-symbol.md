# C++ error: unresolved external symbol

[Documentation](../README.md) · C++ errors

**The linker cannot find a function.**

## The message contains

```
unresolved external symbol
```

## How to fix it

Compile and link the file that defines it, add the library with `-l`, and place libraries after your sources. In C++, wrap C headers in `extern "C"`. Templates belong in headers.

## The same advice applies to

- `undefined reference to`

## Ask Fenvyr about your own error

```
fenvyr explain "paste the error here"
```
