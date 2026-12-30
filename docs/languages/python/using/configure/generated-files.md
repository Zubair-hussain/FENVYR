# Configure Python: Generated files

To reduce build dependencies, Python source code contains multiple generated
files. Commands to regenerate all generated files:

```python
make regen-all
make regen-stdlib-module-names
make regen-limited-abi
make regen-configure
make regen-sbom
make regen-unicodedata
```

The `Makefile.pre.in` file documents generated files, their inputs, and
tools used to regenerate them. Search for `regen-*` make targets.

### configure script

The `make regen-configure` command regenerates the `aclocal.m4` file and
the `configure` script using the `Tools/build/regen-configure.sh` shell
script which uses an Ubuntu container to get the same tools versions and have a
reproducible output.

The container is optional, the following command can be run locally:

```python
autoreconf -ivf -Werror
```

The generated files can change depending on the exact versions of the
tools used.
The container that CPython uses has
[Autoconf](https://gnu.org/software/autoconf) 2.72,
`aclocal` from [Automake](https://www.gnu.org/software/automake) 1.16.5,
and [pkg-config](https://www.freedesktop.org/wiki/Software/pkg-config/) 1.8.1.

Changed in version 3.13
   Autoconf 2.71 and aclocal 1.16.5 and are now used to regenerate
   `configure`.

Changed in version 3.14
   Autoconf 2.72 is now used to regenerate `configure`.

---
Source: Python documentation, https://docs.python.org/3/using/configure.html. Licence: PSF License 2, examples 0BSD.
