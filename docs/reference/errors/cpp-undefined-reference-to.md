# C++ error: undefined reference to

[Documentation](../README.md) · C++ errors

**The linker cannot find a function.**

## The message contains

```
undefined reference to
```

## How to fix it

Compile and link the file that defines it, add the library with `-l`, and place libraries after your sources. In C++, wrap C headers in `extern "C"`. Templates belong in headers.

## The same advice applies to

- `unresolved external symbol`

## Ask Fenvyr about your own error

```
fenvyr explain "paste the error here"
```
