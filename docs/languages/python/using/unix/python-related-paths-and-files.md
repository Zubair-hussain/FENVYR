# Using Python on Unix platforms: Python-related paths and files

These are subject to difference depending on local installation conventions;
are installation-dependent and should be interpreted as for GNU software; they
may be the same.

For example, on most Linux systems, the default for both is `/usr`.

+-----------------------------------------------+------------------------------------------+
| File/directory                                | Meaning                                  |
+===============================================+==========================================+
| `{exec_prefix}/bin/python3`             | Recommended location of the interpreter. |
+-----------------------------------------------+------------------------------------------+
| `{prefix}/lib/python{version}`,         | Recommended locations of the directories |
| `{exec_prefix}/lib/python{version}`     | containing the standard modules.         |
+-----------------------------------------------+------------------------------------------+
| `{prefix}/include/python{version}`,     | Recommended locations of the directories |
| `{exec_prefix}/include/python{version}` | containing the include files needed for  |
|                                               | developing Python extensions and         |
|                                               | embedding the interpreter.               |
+-----------------------------------------------+------------------------------------------+

---
Source: Python documentation, https://docs.python.org/3/using/unix.html. Licence: PSF License 2, examples 0BSD.
