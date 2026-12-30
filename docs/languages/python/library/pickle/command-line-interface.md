# pickle --- Python object serialization: Command-line interface

The `pickle` module can be invoked as a script from the command line,
it will display contents of the pickle files. However, when the pickle file
that you want to examine comes from an untrusted source, `-m pickletools`
is a safer option because it does not execute pickle bytecode, see
`pickletools CLI usage`.

```bash
python -m pickle pickle_file [pickle_file ...]
```

The following option is accepted:

**`pickle_file`**

   A pickle file to read, or `-` to indicate reading from standard input.

---
Source: Python documentation, https://docs.python.org/3/library/pickle.html. Licence: PSF License 2, examples 0BSD.
