# sqlite3 --- DB-API 2.0 interface for SQLite databases

**`sqlite3`**

**Source code:** `Lib/sqlite3/`

   import sqlite3
   src = sqlite3.connect(":memory:", isolation_level=None)
   dst = sqlite3.connect("tutorial.db", isolation_level=None)
   src.backup(dst)
   src.close()
   dst.close()
   del src, dst

SQLite is a C library that provides a lightweight disk-based database that
doesn't require a separate server process and allows accessing the database
using a nonstandard variant of the SQL query language. Some applications can use
SQLite for internal data storage.  It's also possible to prototype an
application using SQLite and then port the code to a larger database such as
PostgreSQL or Oracle.

The `sqlite3` module was written by Gerhard Häring.  It provides an SQL interface
compliant with the DB-API 2.0 specification described by `249`, and
requires the third-party [SQLite](https://sqlite.org/) library.

This document includes four main sections:

* `sqlite3-tutorial` teaches how to use the `sqlite3` module.
* `sqlite3-reference` describes the classes and functions this module
  defines.
* `sqlite3-howtos` details how to handle specific tasks.
* `sqlite3-explanation` provides in-depth background on
  transaction control.

**See also:**

   https://www.sqlite.org
      The SQLite web page; the documentation describes the syntax and the
      available data types for the supported SQL dialect.

   https://www.w3schools.com/sql/
      Tutorial, reference and examples for learning SQL syntax.

   `249` - Database API Specification 2.0
      PEP written by Marc-André Lemburg.

---
Source: Python documentation, https://docs.python.org/3/library/sqlite3.html. Licence: PSF License 2, examples 0BSD.
