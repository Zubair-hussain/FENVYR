# sqlite3 --- DB-API 2.0 interface for SQLite databases: Explanation

### Transaction control

`sqlite3` offers multiple methods of controlling whether,
when and how database transactions are opened and closed.
`sqlite3-transaction-control-autocommit` is recommended,
while `sqlite3-transaction-control-isolation-level`
retains the pre-Python 3.12 behaviour.

#### Transaction control via the `autocommit` attribute

The recommended way of controlling transaction behaviour is through
the `Connection.autocommit` attribute,
which should preferably be set using the *autocommit* parameter
of `connect`.

It is suggested to set *autocommit* to `False`,
which implies `249`-compliant transaction control.
This means:

* `sqlite3` ensures that a transaction is always open,
  so `connect`, `Connection.commit`, and `Connection.rollback`
  will implicitly open a new transaction
  (immediately after closing the pending one, for the latter two).
  `sqlite3` uses `BEGIN DEFERRED` statements when opening transactions.
* Transactions should be committed explicitly using `commit`.
* Transactions should be rolled back explicitly using `rollback`.
* An implicit rollback is performed if the database is
  `Connection.close`-ed with pending changes.

Set *autocommit* to `True` to enable SQLite's autocommit mode.
In this mode, `Connection.commit` and `Connection.rollback`
have no effect.
Note that SQLite's autocommit mode is distinct from
the `249`-compliant `Connection.autocommit` attribute;
use `Connection.in_transaction` to query
the low-level SQLite autocommit mode.

Set *autocommit* to `LEGACY_TRANSACTION_CONTROL`
to leave transaction control behaviour to the
`Connection.isolation_level` attribute.
See `sqlite3-transaction-control-isolation-level` for more information.

#### Transaction control via the `isolation_level` attribute

**Note:**

   The recommended way of controlling transactions is via the
   `Connection.autocommit` attribute.
   See `sqlite3-transaction-control-autocommit`.

If `Connection.autocommit` is set to
`LEGACY_TRANSACTION_CONTROL` (the default),
transaction behaviour is controlled using
the `Connection.isolation_level` attribute.
Otherwise, `isolation_level` has no effect.

If the connection attribute `Connection.isolation_level`
is not `None`,
new transactions are implicitly opened before
`Cursor.execute` and `Cursor.executemany` executes
`INSERT`, `UPDATE`, `DELETE`, or `REPLACE` statements;
for other statements, no implicit transaction handling is performed.
Use the `Connection.commit` and `Connection.rollback` methods
to respectively commit and roll back pending transactions.
You can choose the underlying SQLite transaction behaviour —
that is, whether and what type of `BEGIN` statements `sqlite3`
implicitly executes –
via the `Connection.isolation_level` attribute.

If `Connection.isolation_level` is set to `None`,
no transactions are implicitly opened at all.
This leaves the underlying SQLite library in autocommit mode,
but also allows the user to perform their own transaction handling
using explicit SQL statements.
The underlying SQLite library autocommit mode can be queried using the
`Connection.in_transaction` attribute.

The `Cursor.executescript` method implicitly commits
any pending transaction before execution of the given SQL script,
regardless of the value of `Connection.isolation_level`.

Changed in version 3.6
   `sqlite3` used to implicitly commit an open transaction before DDL
   statements.  This is no longer the case.

Changed in version 3.12
   The recommended way of controlling transactions is now via the
   `Connection.autocommit` attribute.

   import os
   os.remove("backup.db")
   os.remove("dump.sql")
   os.remove("example.db")
   os.remove("tutorial.db")

---
Source: Python documentation, https://docs.python.org/3/library/sqlite3.html. Licence: PSF License 2, examples 0BSD.
