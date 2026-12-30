# Embedding Python in Another Application: Compiling and Linking under Unix-like systems

It is not necessarily trivial to find the right flags to pass to your
compiler (and linker) in order to embed the Python interpreter into your
application, particularly because Python needs to load library modules
implemented as C dynamic extensions (`.so` files) linked against
it.

To find out the required compiler and linker flags, you can execute the
`python{X.Y}-config` script which is generated as part of the
installation process (a `python3-config` script may also be
available).  This script has several options, of which the following will
be directly useful to you:

* `pythonX.Y-config --cflags` will give you the recommended flags when
  compiling:

```shell-session
$ /opt/bin/python3.11-config --cflags
-I/opt/include/python3.11 -I/opt/include/python3.11 -Wsign-compare  -DNDEBUG -g -fwrapv -O3 -Wall
```

* `pythonX.Y-config --ldflags --embed` will give you the recommended flags
  when linking:

```shell-session
$ /opt/bin/python3.11-config --ldflags --embed
-L/opt/lib/python3.11/config-3.11-x86_64-linux-gnu -L/opt/lib -lpython3.11 -lpthread -ldl  -lutil -lm
```

**Note:**
   To avoid confusion between several Python installations (and especially
   between the system Python and your own compiled Python), it is recommended
   that you use the absolute path to `python{X.Y}-config`, as in the above
   example.

If this procedure doesn't work for you (it is not guaranteed to work for
all Unix-like platforms; however, we welcome `bug reports`)
you will have to read your system's documentation about dynamic linking and/or
examine Python's `Makefile` (use `sysconfig.get_makefile_filename`
to find its location) and compilation
options.  In this case, the `sysconfig` module is a useful tool to
programmatically extract the configuration values that you will want to
combine together.  For example:

```python
>>> import sysconfig
>>> sysconfig.get_config_var('LIBS')
'-lpthread -ldl  -lutil'
>>> sysconfig.get_config_var('LINKFORSHARED')
'-Xlinker -export-dynamic'
```

---
Source: Python documentation, https://docs.python.org/3/extending/embedding.html. Licence: PSF License 2, examples 0BSD.
