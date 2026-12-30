# Setting up and using gccgo: Building

Building gccgo is just like building GCC
with one or two additional options. See
the instructions on the gcc web
site. When you run `configure`, add the
option `--enable-languages=c,c++,go` (along with other
languages you may want to build). If you are targeting a 32-bit x86,
then you will want to build gccgo to default to
supporting locked compare and exchange instructions; do this by also
using the `configure` option `--with-arch=i586`
(or a newer architecture, depending on where you need your programs to
run). If you are targeting a 64-bit x86, but sometimes want to use
the `-m32` option, then use the `configure`
option `--with-arch-32=i586`.

### Gold

Note: The gold linker is deprecated as of GNU Binutils 2.44 (February 2025)
and may be removed in future releases. Consider using
lld (LLVM's linker) as an alternative,
which also supports split stacks on x86_64.

On x86 GNU/Linux systems the gccgo compiler is able to
use a small discontiguous stack for goroutines. This permits programs
to run many more goroutines, since each goroutine can use a relatively
small stack. Doing this requires using a linker that supports split stacks.
The gold linker version 2.22 or later supports this feature,
as does lld.

If you still need to use gold, you can either install GNU binutils 2.22 or later
(note: as of binutils 2.44, gold is in a separate binutils-with-gold tarball),
or you can build gold yourself.

To build gold yourself, build the GNU binutils,
using `--enable-gold=default` when you run
the `configure` script. Before building, you must install
the flex and bison packages. A typical sequence would look like
this (you can replace `/opt/gold` with any directory to
which you have write access):

```go
git clone git://sourceware.org/git/binutils-gdb.git
mkdir binutils-objdir
cd binutils-objdir
../binutils-gdb/configure --enable-gold=default --prefix=/opt/gold
make
make install
```

However you install gold, when you configure gccgo, use the
option `--with-ld=GOLD_BINARY`.
Similarly, for lld use `--with-ld=/path/to/ld.lld`.

### Prerequisites

A number of prerequisites are required to build GCC, as
described on
the gcc web
site. It is important to install all the prerequisites before
running the gcc `configure` script.
The prerequisite libraries can be conveniently downloaded using the
script `contrib/download_prerequisites` in the GCC sources.

### Build commands

Once all the prerequisites are installed, then a typical build and
install sequence would look like this (only use
the `--with-ld` option if you are using the gold linker as
described above):

```go
git clone --branch devel/gccgo git://gcc.gnu.org/git/gcc.git gccgo
mkdir objdir
cd objdir
../gccgo/configure --prefix=/opt/gccgo --enable-languages=c,c++,go --with-ld=/opt/gold/bin/ld
make
make install
```

---
Source: The Go project, https://go.dev/doc/install/gccgo. Licence: BSD 3-Clause, text CC BY 4.0.
