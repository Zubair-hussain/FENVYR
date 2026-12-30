# sqlite3 --- DB-API 2.0 interface for SQLite databases: Reference

### Module functions

**`connect(database, *, timeout=5.0, detect_types=0, \`**

                      isolation_level="DEFERRED", check_same_thread=True, \
                      factory=sqlite3.Connection, cached_statements=128, \
                      uri=False, \
                      autocommit=sqlite3.LEGACY_TRANSACTION_CONTROL)

   Open a connection to an SQLite database.

   :param database:
       The path to the database file to be opened.
       You can pass `":memory:"` to create an [SQLite database existing only
       in memory](https://sqlite.org/inmemorydb.html), and open a connection
       to it.
   :type database: `path-like object`

   :param float timeout:
       How many seconds the connection should wait before raising
       an `OperationalError` when a table is locked.
       If another connection opens a transaction to modify a table,
       that table will be locked until the transaction is committed.
       Default five seconds.

   :param int detect_types:
       Control whether and how data types not
       `natively supported by SQLite`
       are looked up to be converted to Python types,
       using the converters registered with `register_converter`.
       Set it to any combination (using `|`, bitwise or) of
       `PARSE_DECLTYPES` and `PARSE_COLNAMES`
       to enable this.
       Column names take precedence over declared types if both flags are set.
       By default (`0`), type detection is disabled.

   :param isolation_level:
       Control legacy transaction handling behaviour.
       See `Connection.isolation_level` and
       `sqlite3-transaction-control-isolation-level` for more information.
       Can be `"DEFERRED"` (default), `"EXCLUSIVE"` or `"IMMEDIATE"`;
       or `None` to disable opening transactions implicitly.
       Has no effect unless `Connection.autocommit` is set to
       `sqlite3.LEGACY_TRANSACTION_CONTROL` (the default).
   :type isolation_level: str | None

   :param bool check_same_thread:
       If `True` (default), `ProgrammingError` will be raised
       if the database connection is used by a thread
       other than the one that created it.
       If `False`, the connection may be accessed in multiple threads;
       write operations may need to be serialized by the user
       to avoid data corruption.
       See `threadsafety` for more information.

   :param ~sqlite3.Connection factory:
       A custom subclass of `Connection` to create the connection with,
       if not the default `Connection` class.

   :param int cached_statements:
       The number of statements that `sqlite3`
       should internally cache for this connection, to avoid parsing overhead.
       By default, 128 statements.

   :param bool uri:
       If set to `True`, *database* is interpreted as a
       `URI (Uniform Resource Identifier)` with a file path
       and an optional query string.
       The scheme part *must* be `"file:"`,
       and the path can be relative or absolute.
       The query string allows passing parameters to SQLite,
       enabling various `sqlite3-uri-tricks`.

   :param autocommit:
       Control `249` transaction handling behaviour.
       See `Connection.autocommit` and
       `sqlite3-transaction-control-autocommit` for more information.
       *autocommit* currently defaults to
       `sqlite3.LEGACY_TRANSACTION_CONTROL`.
       The default will change to `False` in a future Python release.
   :type autocommit: bool

   :rtype: ~sqlite3.Connection

   Changed in version 3.4
      Added the *uri* parameter.

   Changed in version 3.7
      *database* can now also be a `path-like object`, not only a string.

   Changed in version 3.10
      Added the `sqlite3.connect/handle` auditing event.

   Changed in version 3.12
      Added the *autocommit* parameter.

   Changed in version 3.15
      All parameters except *database* are now keyword-only.

**`complete_statement(statement)`**

   Return `True` if the string *statement* appears to contain
   one or more complete SQL statements.
   No syntactic verification or parsing of any kind is performed,
   other than checking that there are no unclosed string literals
   and the statement is terminated by a semicolon.

   For example:

```python
>>> sqlite3.complete_statement("SELECT foo FROM bar;")
True
>>> sqlite3.complete_statement("SELECT foo")
False
```

   This function may be useful during command-line input
   to determine if the entered text seems to form a complete SQL statement,
   or if additional input is needed before calling `Cursor.execute`.

   See `runsource` in `Lib/sqlite3/__main__.py`
   for real-world use.

**`enable_callback_tracebacks(flag, /)`**

   Enable or disable callback tracebacks.
   By default you will not get any tracebacks in user-defined functions,
   aggregates, converters, authorizer callbacks etc. If you want to debug them,
   you can call this function with *flag* set to `True`. Afterwards, you
   will get tracebacks from callbacks on `sys.stderr`. Use `False`
   to disable the feature again.

   **Note:**

      Errors in user-defined function callbacks are logged as unraisable exceptions.
      Use an `unraisable hook handler` for
      introspection of the failed callback.

**`register_adapter(type, adapter, /)`**

   Register an *adapter* `callable` to adapt the Python type *type*
   into an SQLite type.
   The adapter is called with a Python object of type *type* as its sole
   argument, and must return a value of a
   `type that SQLite natively understands`.

**`register_converter(typename, converter, /)`**

   Register the *converter* `callable` to convert SQLite objects of type
   *typename* into a Python object of a specific type.
   The converter is invoked for all SQLite values of type *typename*;
   it is passed a `bytes` object and should return an object of the
   desired Python type.
   Consult the parameter *detect_types* of
   `connect` for information regarding how type detection works.

   Note: *typename* and the name of the type in your query are matched
   case-insensitively.

### Module constants

**`LEGACY_TRANSACTION_CONTROL`**

   Set `Connection.autocommit` to this constant to select
   old style (pre-Python 3.12) transaction control behaviour.
   See `sqlite3-transaction-control-isolation-level` for more information.

**`PARSE_DECLTYPES`**

   Pass this flag value to the *detect_types* parameter of
   `connect` to look up a converter function using
   the declared types for each column.
   The types are declared when the database table is created.
   `sqlite3` will look up a converter function using the first word of the
   declared type as the converter dictionary key.
   For example:

```sql
CREATE TABLE test(
   i integer primary key,  -- will look up a converter named "integer"
   p point,                -- will look up a converter named "point"
   n number(10)            -- will look up a converter named "number"
 )
```

   This flag may be combined with `PARSE_COLNAMES` using the `|`
   (bitwise or) operator.

   **Note:**

      Expressions such as `MAX(p)` have no declared type, so their results use
      the `default type conversions`.
      Use `PARSE_COLNAMES` to specify a converter for such expressions.

**`PARSE_COLNAMES`**

   Pass this flag value to the *detect_types* parameter of
   `connect` to look up a converter function by
   using the type name, parsed from the query column name,
   as the converter dictionary key.
   The query column name must be wrapped in double quotes (`"`)
   and the type name must be wrapped in square brackets (`[]`).

```sql
SELECT MAX(p) as "p [point]" FROM test;  -- will look up converter "point"
```

   This flag may be combined with `PARSE_DECLTYPES` using the `|`
   (bitwise or) operator.

**`SQLITE_OK`**

          SQLITE_DENY
          SQLITE_IGNORE

   Flags that should be returned by the *authorizer_callback* `callable`
   passed to `Connection.set_authorizer`, to indicate whether:

   * Access is allowed (`SQLITE_OK`),
   * The SQL statement should be aborted with an error (`SQLITE_DENY`)
   * The column should be treated as a `NULL` value (`SQLITE_IGNORE`)

**`apilevel`**

   String constant stating the supported DB-API level. Required by the DB-API.
   Hard-coded to `"2.0"`.

**`paramstyle`**

   String constant stating the type of parameter marker formatting expected by
   the `sqlite3` module. Required by the DB-API. Hard-coded to
   `"qmark"`.

   **Note:**

      The `named` DB-API parameter style is also supported.

**`SQLITE_VERSION`**

   The version string of the SQLite library that was used for building
   the module.
   This may be different from the SQLite library actually used at runtime,
   which is available as `sqlite_version`.

   New in version 3.16

**`sqlite_version`**

   Version number of the runtime SQLite library as a `string`.

**`SQLITE_VERSION_INFO`**

   A named tuple containing the three components of the SQLite library
   version that was used for building the module:
   *major*, *minor*, and *patch*.
   All values are integers.
   The components can also be accessed by name,
   so `sqlite3.SQLITE_VERSION_INFO[0]` is equivalent to
   `sqlite3.SQLITE_VERSION_INFO.major` and so on.
   This may be different from the SQLite library actually used at runtime,
   which is available as `sqlite_version_info`.

   New in version 3.16

**`sqlite_version_info`**

   A named tuple containing the version of the runtime SQLite library,
   with the same fields as `SQLITE_VERSION_INFO`.

   Changed in version 3.16
      It is now a named tuple.

**`SQLITE_KEYWORDS`**

   A `tuple` containing all SQLite keywords.

   This constant is only available if Python was compiled with SQLite
   3.24.0 or greater.

   New in version 3.15

**`threadsafety`**

   Integer constant required by the DB-API 2.0, stating the level of thread
   safety the `sqlite3` module supports. This attribute is set based on
   the default [threading mode](https://sqlite.org/threadsafe.html) the
   underlying SQLite library is compiled with. The SQLite threading modes are:

   1. **Single-thread**: In this mode, all mutexes are disabled and SQLite is
      unsafe to use in more than a single thread at once.
   2. **Multi-thread**: In this mode, SQLite can be safely used by multiple
      threads provided that no single database connection is used
      simultaneously in two or more threads.
   3. **Serialized**: In serialized mode, SQLite can be safely used by
      multiple threads with no restriction.

   The mappings from SQLite threading modes to DB-API 2.0 threadsafety levels
   are as follows:

   +------------------+----------------------+----------------------+-------------------------------+
   | SQLite threading | `threadsafety   | SQLITE_THREADSAFE | DB-API 2.0 meaning            |
   | mode             | <0249#threadsafety>` |                      |                               |
   +==================+======================+======================+===============================+
   | single-thread    | 0                    | 0                    | Threads may not share the     |
   |                  |                      |                      | module                        |
   +------------------+----------------------+----------------------+-------------------------------+
   | multi-thread     | 1                    | 2                    | Threads may share the module, |
   |                  |                      |                      | but not connections           |
   +------------------+----------------------+----------------------+-------------------------------+
   | serialized       | 3                    | 1                    | Threads may share the module, |
   |                  |                      |                      | connections and cursors       |
   +------------------+----------------------+----------------------+-------------------------------+

   Changed in version 3.11
      Set *threadsafety* dynamically instead of hard-coding it to `1`.

**`SQLITE_DBCONFIG_DEFENSIVE`**

          SQLITE_DBCONFIG_DQS_DDL
          SQLITE_DBCONFIG_DQS_DML
          SQLITE_DBCONFIG_ENABLE_FKEY
          SQLITE_DBCONFIG_ENABLE_FTS3_TOKENIZER
          SQLITE_DBCONFIG_ENABLE_LOAD_EXTENSION
          SQLITE_DBCONFIG_ENABLE_QPSG
          SQLITE_DBCONFIG_ENABLE_TRIGGER
          SQLITE_DBCONFIG_ENABLE_VIEW
          SQLITE_DBCONFIG_LEGACY_ALTER_TABLE
          SQLITE_DBCONFIG_LEGACY_FILE_FORMAT
          SQLITE_DBCONFIG_NO_CKPT_ON_CLOSE
          SQLITE_DBCONFIG_RESET_DATABASE
          SQLITE_DBCONFIG_TRIGGER_EQP
          SQLITE_DBCONFIG_TRUSTED_SCHEMA
          SQLITE_DBCONFIG_WRITABLE_SCHEMA

   These constants are used for the `Connection.setconfig`
   and `Connection.getconfig` methods.

   The availability of these constants varies depending on the version of SQLite
   Python was compiled with.

   New in version 3.12

   **See also:**

     https://www.sqlite.org/c3ref/c_dbconfig_defensive.html
        SQLite docs: Database Connection Configuration Options

   The `version` and `version_info` constants.

### Connection objects

**`Connection`**

   Each open SQLite database is represented by a `Connection` object,
   which is created using `sqlite3.connect`.
   Their main purpose is creating `Cursor` objects,
   and `sqlite3-controlling-transactions`.

   **See also:**

      * `sqlite3-connection-shortcuts`
      * `sqlite3-connection-context-manager`

   Changed in version 3.13

      A `ResourceWarning` is emitted if `close` is not called before
      a `Connection` object is deleted.

   An SQLite database connection has the following attributes and methods:

   **`cursor(factory=Cursor)`**

      Create and return a `Cursor` object.
      The cursor method accepts a single optional parameter *factory*. If
      supplied, this must be a `callable` returning
      an instance of `Cursor` or its subclasses.

   **`blobopen(table, column, rowid, /, *, readonly=False, name="main")`**

      Open a `Blob` handle to an existing
      `BLOB (Binary Large OBject)`.

      :param str table:
          The name of the table where the blob is located.

      :param str column:
          The name of the column where the blob is located.

      :param int rowid:
          The row id where the blob is located.

      :param bool readonly:
          Set to `True` if the blob should be opened without write
          permissions.
          Defaults to `False`.

      :param str name:
          The name of the database where the blob is located.
          Defaults to `"main"`.

      :raises OperationalError:
          When trying to open a blob in a `WITHOUT ROWID` table.

      :rtype: Blob

      **Note:**

         The blob size cannot be changed using the `Blob` class.
         Use the SQL function `zeroblob` to create a blob with a fixed size.

      New in version 3.11

   **`commit()`**

      Commit any pending transaction to the database.
      If `autocommit` is `True`, or there is no open transaction,
      this method does nothing.
      If `autocommit` is `False`, a new transaction is implicitly
      opened if a pending transaction was committed by this method.

   **`rollback()`**

      Roll back to the start of any pending transaction.
      If `autocommit` is `True`, or there is no open transaction,
      this method does nothing.
      If `autocommit` is `False`, a new transaction is implicitly
      opened if a pending transaction was rolled back by this method.

   **`close()`**

      Close the database connection.
      If `autocommit` is `False`,
      any pending transaction is implicitly rolled back.
      If `autocommit` is `True` or `LEGACY_TRANSACTION_CONTROL`,
      no implicit transaction control is executed.
      Make sure to `commit` before closing
      to avoid losing pending changes.

   **`execute(sql, parameters=(), /)`**

      Create a new `Cursor` object and call
      `Cursor.execute` on it with the given *sql* and *parameters*.
      Return the new cursor object.

   **`executemany(sql, parameters, /)`**

      Create a new `Cursor` object and call
      `Cursor.executemany` on it with the given *sql* and *parameters*.
      Return the new cursor object.

   **`executescript(sql_script, /)`**

      Create a new `Cursor` object and call
      `Cursor.executescript` on it with the given *sql_script*.
      Return the new cursor object.

   **`create_function(name, narg, func, /, *, deterministic=False)`**

      Create or remove a user-defined SQL function.

      :param str name:
          The name of the SQL function.

      :param int narg:
          The number of arguments the SQL function can accept.
          If `-1`, it may take any number of arguments.

      :param func:
          A `callable` that is called when the SQL function is invoked.
          The callable must return `a type natively supported by SQLite`.
          Set to `None` to remove an existing SQL function.
      :type func: `callback` | None

      :param bool deterministic:
          If `True`, the created SQL function is marked as
          [deterministic](https://sqlite.org/deterministic.html),
          which allows SQLite to perform additional optimizations.

      Changed in version 3.8
         Added the *deterministic* parameter.

      Changed in version 3.15
         The first three parameters are now positional-only.

      Example:

```python
>>> import hashlib
>>> def md5sum(t):
...     return hashlib.md5(t).hexdigest()
>>> con = sqlite3.connect(":memory:")
>>> con.create_function("md5", 1, md5sum)
>>> for row in con.execute("SELECT md5(?)", (b"foo",)):
...     print(row)
('acbd18db4cc2f85cedef654fccc4a4d8',)
>>> con.close()
```

   **`create_aggregate(name, n_arg, aggregate_class, /)`**

      Create or remove a user-defined SQL aggregate function.

      :param str name:
          The name of the SQL aggregate function.

      :param int n_arg:
          The number of arguments the SQL aggregate function can accept.
          If `-1`, it may take any number of arguments.

      :param aggregate_class:
          A class must implement the following methods:

          * `step()`: Add a row to the aggregate.
          * `finalize()`: Return the final result of the aggregate as
            `a type natively supported by SQLite`.

          The number of arguments that the `step()` method must accept
          is controlled by *n_arg*.

          Set to `None` to remove an existing SQL aggregate function.
      :type aggregate_class: `class` | None

      Changed in version 3.15
         All three parameters are now positional-only.

      Example:

```python
class MySum:
    def __init__(self):
        self.count = 0

    def step(self, value):
        self.count += value

    def finalize(self):
        return self.count

con = sqlite3.connect(":memory:")
con.create_aggregate("mysum", 1, MySum)
cur = con.execute("CREATE TABLE test(i)")
cur.execute("INSERT INTO test(i) VALUES(1)")
cur.execute("INSERT INTO test(i) VALUES(2)")
cur.execute("SELECT mysum(i) FROM test")
print(cur.fetchone()[0])

con.close()
```

         :hide:

         3

   **`create_window_function(name, num_params, aggregate_class, /)`**

      Create or remove a user-defined aggregate window function.

      :param str name:
          The name of the SQL aggregate window function to create or remove.

      :param int num_params:
          The number of arguments the SQL aggregate window function can accept.
          If `-1`, it may take any number of arguments.

      :param aggregate_class:
          A class that must implement the following methods:

          * `step()`: Add a row to the current window.
          * `value()`: Return the current value of the aggregate.
          * `inverse()`: Remove a row from the current window.
          * `finalize()`: Return the final result of the aggregate as
            `a type natively supported by SQLite`.

          The number of arguments that the `step()` and `inverse()` methods
          must accept is controlled by *num_params*.

          Set to `None` to remove an existing SQL aggregate window function.

      :raises NotSupportedError:
          If used with a version of SQLite older than 3.25.0,
          which does not support aggregate window functions.

      :type aggregate_class: `class` | None

      New in version 3.11

      Example:

```python
# Example taken from https://www.sqlite.org/windowfunctions.html#udfwinfunc
class WindowSumInt:
    def __init__(self):
        self.count = 0

    def step(self, value):
        """Add a row to the current window."""
        self.count += value

    def value(self):
        """Return the current value of the aggregate."""
        return self.count

    def inverse(self, value):
        """Remove a row from the current window."""
        self.count -= value

    def finalize(self):
        """Return the final value of the aggregate.

        Any clean-up actions should be placed here.
        """
        return self.count

con = sqlite3.connect(":memory:")
cur = con.execute("CREATE TABLE test(x, y)")
values = [
    ("a", 4),
    ("b", 5),
    ("c", 3),
    ("d", 8),
    ("e", 1),
]
cur.executemany("INSERT INTO test VALUES(?, ?)", values)
con.create_window_function("sumint", 1, WindowSumInt)
cur.execute("""
    SELECT x, sumint(y) OVER (
        ORDER BY x ROWS BETWEEN 1 PRECEDING AND 1 FOLLOWING
    ) AS sum_y
    FROM test ORDER BY x
""")
print(cur.fetchall())
con.close()
```

         :hide:

         [('a', 9), ('b', 12), ('c', 16), ('d', 12), ('e', 9)]

   **`create_collation(name, callable, /)`**

      Create a collation named *name* using the collating function *callable*.
      *callable* is passed two `string` arguments,
      and it should return an `integer`:

      * `1` if the first is ordered higher than the second
      * `-1` if the first is ordered lower than the second
      * `0` if they are ordered equal

      The following example shows a reverse sorting collation:

```python
def collate_reverse(string1, string2):
    if string1 == string2:
        return 0
    elif string1 < string2:
        return 1
    else:
        return -1

con = sqlite3.connect(":memory:")
con.create_collation("reverse", collate_reverse)

cur = con.execute("CREATE TABLE test(x)")
cur.executemany("INSERT INTO test(x) VALUES(?)", [("a",), ("b",)])
cur.execute("SELECT x FROM test ORDER BY x COLLATE reverse")
for row in cur:
    print(row)
con.close()
```

         :hide:

         ('b',)
         ('a',)

      Remove a collation function by setting *callable* to `None`.

      Changed in version 3.11
         The collation name can contain any Unicode character.  Earlier, only
         ASCII characters were allowed.

   **`interrupt()`**

      Call this method from a different thread to abort any queries that might
      be executing on the connection.
      Aborted queries will raise an `OperationalError`.

   **`set_authorizer(authorizer_callback, /)`**

      Register `callable` *authorizer_callback* to be invoked
      for each attempt to access a column of a table in the database.
      The callback should return one of `SQLITE_OK`,
      `SQLITE_DENY`, or `SQLITE_IGNORE`
      to signal how access to the column should be handled
      by the underlying SQLite library.

      The first argument to the callback signifies what kind of operation is to be
      authorized. The second and third argument will be arguments or `None`
      depending on the first argument. The 4th argument is the name of the database
      ("main", "temp", etc.) if applicable. The 5th argument is the name of the
      inner-most trigger or view that is responsible for the access attempt or
      `None` if this access attempt is directly from input SQL code.

      Please consult the SQLite documentation about the possible values for the first
      argument and the meaning of the second and third argument depending on the first
      one. All necessary constants are available in the `sqlite3` module.

      Passing `None` as *authorizer_callback* will disable the authorizer.

      Changed in version 3.11
         Added support for disabling the authorizer using `None`.

      Changed in version 3.15
         The only parameter is now positional-only.

   **`set_progress_handler(progress_handler, /, n)`**

      Register `callable` *progress_handler* to be invoked for every *n*
      instructions of the SQLite virtual machine. This is useful if you want to
      get called from SQLite during long-running operations, for example to update
      a GUI.

      If you want to clear any previously installed progress handler, call the
      method with `None` for *progress_handler*.

      Returning a non-zero value from the handler function will terminate the
      currently executing query and cause it to raise a `DatabaseError`
      exception.

      Changed in version 3.15
         The first parameter is now positional-only.

   **`set_trace_callback(trace_callback, /)`**

      Register `callable` *trace_callback* to be invoked
      for each SQL statement that is actually executed by the SQLite backend.

      The only argument passed to the callback is the statement (as
      `str`) that is being executed. The return value of the callback is
      ignored. Note that the backend does not only run statements passed to the
      `Cursor.execute` methods.  Other sources include the
      `transaction management` of the
      `sqlite3` module and the execution of triggers defined in the current
      database.

      Passing `None` as *trace_callback* will disable the trace callback.

      **Note:**
         Exceptions raised in the trace callback are not propagated. As a
         development and debugging aid, use
         `sqlite3.enable_callback_tracebacks` to enable printing
         tracebacks from exceptions raised in the trace callback.

      New in version 3.3

      Changed in version 3.15
         The first parameter is now positional-only.

   **`enable_load_extension(enabled, /)`**

      Enable the SQLite engine to load SQLite extensions from shared libraries
      if *enabled* is `True`;
      else, disallow loading SQLite extensions.
      SQLite extensions can define new functions,
      aggregates or whole new virtual table implementations.  One well-known
      extension is the fulltext-search extension distributed with SQLite.

      **Note:**

         The `sqlite3` module is not built with loadable extension support by
         default, because some platforms (notably macOS) have SQLite
         libraries which are compiled without this feature.
         To get loadable extension support,
         you must pass the `--enable-loadable-sqlite-extensions` option
         to `configure`.

      New in version 3.2

      Changed in version 3.10
         Added the `sqlite3.enable_load_extension` auditing event.

```python
con.enable_load_extension(True)

# Load the fulltext search extension
con.execute("select load_extension('./fts3.so')")

# alternatively you can load the extension using an API call:
# con.load_extension("./fts3.so")

# disable extension loading again
con.enable_load_extension(False)

# example from SQLite wiki
con.execute("CREATE VIRTUAL TABLE recipe USING fts3(name, ingredients)")
con.executescript("""
    INSERT INTO recipe (name, ingredients) VALUES('broccoli stew', 'broccoli peppers cheese tomatoes');
    INSERT INTO recipe (name, ingredients) VALUES('pumpkin stew', 'pumpkin onions garlic celery');
    INSERT INTO recipe (name, ingredients) VALUES('broccoli pie', 'broccoli cheese onions flour');
    INSERT INTO recipe (name, ingredients) VALUES('pumpkin pie', 'pumpkin sugar flour butter');
    """)
for row in con.execute("SELECT rowid, name, ingredients FROM recipe WHERE name MATCH 'pie'"):
    print(row)
```

   **`load_extension(path, /, *, entrypoint=None)`**

      Load an SQLite extension from a shared library.
      Enable extension loading with `enable_load_extension` before
      calling this method.

      :param str path:

         The path to the SQLite extension.

      :param entrypoint:

         Entry point name.
         If `None` (the default),
         SQLite will come up with an entry point name of its own;
         see the SQLite docs Loading an Extension for details.

      :type entrypoint: str | None

      New in version 3.2

      Changed in version 3.10
         Added the `sqlite3.load_extension` auditing event.

      Changed in version 3.12
         Added the *entrypoint* parameter.

   **`iterdump(*, filter=None)`**

      Return an `iterator` to dump the database as SQL source code.
      Useful when saving an in-memory database for later restoration.
      Similar to the `.dump` command in the `sqlite3` shell.

      :param filter:

        An optional `LIKE` pattern for database objects to dump, e.g. `prefix_%`.
        If `None` (the default), all database objects will be included.

      :type filter: str | None

      Example:

```python
# Convert file example.db to SQL dump file dump.sql
con = sqlite3.connect('example.db')
with open('dump.sql', 'w') as f:
    for line in con.iterdump():
        f.write('%s\n' % line)
con.close()
```

      **See also:**

         `sqlite3-howto-encoding`

      Changed in version 3.13
         Added the *filter* parameter.

   **`backup(target, *, pages=-1, progress=None, name="main", sleep=0.250)`**

      Create a backup of an SQLite database.

      Works even if the database is being accessed by other clients
      or concurrently by the same connection.

      :param ~sqlite3.Connection target:
          The database connection to save the backup to.

      :param int pages:
          The number of pages to copy at a time.
          If equal to or less than `0`,
          the entire database is copied in a single step.
          Defaults to `-1`.

      :param progress:
          If set to a `callable`,
          it is invoked with three integer arguments for every backup iteration:
          the *status* of the last iteration,
          the *remaining* number of pages still to be copied,
          and the *total* number of pages.
          Defaults to `None`.
      :type progress: `callback` | None

      :param str name:
          The name of the database to back up.
          Either `"main"` (the default) for the main database,
          `"temp"` for the temporary database,
          or the name of a custom database as attached using the
          `ATTACH DATABASE` SQL statement.

      :param float sleep:
          The number of seconds to wait before retrying a backup step
          when the database is busy or locked.

      Example 1, copy an existing database into another:

```python
def progress(status, remaining, total):
    print(f'Copied {total-remaining} of {total} pages...')

src = sqlite3.connect('example.db')
dst = sqlite3.connect('backup.db')
with dst:
    src.backup(dst, pages=1, progress=progress)
dst.close()
src.close()
```

         :hide:

         Copied 0 of 0 pages...

      Example 2, copy an existing database into a transient copy:

```python
src = sqlite3.connect('example.db')
dst = sqlite3.connect(':memory:')
src.backup(dst)
dst.close()
src.close()
```

      New in version 3.7

      **See also:**

         `sqlite3-howto-encoding`

   **`getlimit(category, /)`**

      Get a connection runtime limit.

      :param int category:
         The SQLite limit category to be queried.

      :rtype: int

      :raises ProgrammingError:
         If *category* is not recognised by the underlying SQLite library.

      Example, query the maximum length of an SQL statement
      for `Connection` `con` (the default is 1000000000):

         import sqlite3
         con = sqlite3.connect(":memory:")
         con.setlimit(sqlite3.SQLITE_LIMIT_SQL_LENGTH, 1_000_000_000)
         con.setlimit(sqlite3.SQLITE_LIMIT_ATTACHED, 10)

```python
>>> con.getlimit(sqlite3.SQLITE_LIMIT_SQL_LENGTH)
1000000000
```

      New in version 3.11

   **`setlimit(category, limit, /)`**

      Set a connection runtime limit.
      Attempts to increase a limit above its hard upper bound are silently
      truncated to the hard upper bound. Regardless of whether or not the limit
      was changed, the prior value of the limit is returned.

      :param int category:
         The SQLite limit category to be set.

      :param int limit:
         The value of the new limit.
         If negative, the current limit is unchanged.

      :rtype: int

      :raises ProgrammingError:
         If *category* is not recognised by the underlying SQLite library.

      Example, limit the number of attached databases to 1
      for `Connection` `con` (the default limit is 10):

```python
>>> con.setlimit(sqlite3.SQLITE_LIMIT_ATTACHED, 1)
10
>>> con.getlimit(sqlite3.SQLITE_LIMIT_ATTACHED)
1
```

         con.close()

      New in version 3.11

   **`getconfig(op, /)`**

      Query a boolean connection configuration option.

      :param int op:
         A `SQLITE_DBCONFIG code`.

      :rtype: bool

      New in version 3.12

   **`setconfig(op, enable=True, /)`**

      Set a boolean connection configuration option.

      :param int op:
         A `SQLITE_DBCONFIG code`.

      :param bool enable:
         `True` if the configuration option should be enabled (default);
         `False` if it should be disabled.

      New in version 3.12

   **`serialize(*, name="main")`**

      Serialize a database into a `bytes` object.  For an
      ordinary on-disk database file, the serialization is just a copy of the
      disk file.  For an in-memory database or a "temp" database, the
      serialization is the same sequence of bytes which would be written to
      disk if that database were backed up to disk.

      :param str name:
         The database name to be serialized.
         Defaults to `"main"`.

      :rtype: bytes

      **Note:**

         This method is only available if the underlying SQLite library has the
         serialize API.

      New in version 3.11

   **`deserialize(data, /, *, name="main")`**

      Deserialize a `serialized` database into a
      `Connection`.
      This method causes the database connection to disconnect from database
      *name*, and reopen *name* as an in-memory database based on the
      serialization contained in *data*.

      :param bytes data:
         A serialized database.

      :param str name:
         The database name to deserialize into.
         Defaults to `"main"`.

      :raises OperationalError:
         If the database connection is currently involved in a read
         transaction or a backup operation.

      :raises DatabaseError:
         If *data* does not contain a valid SQLite database.

      :raises OverflowError:
         If `len(data)` is larger than `2**63 - 1`.

      **Note:**

         This method is only available if the underlying SQLite library has the
         deserialize API.

      New in version 3.11

   **`autocommit`**

      This attribute controls `249`-compliant transaction behaviour.
      `autocommit` has three allowed values:

      * `False`: Select `249`-compliant transaction behaviour,
        implying that `sqlite3` ensures a transaction is always open.
        Use `commit` and `rollback` to close transactions.

        This is the recommended value of `autocommit`.

      * `True`: Use SQLite's autocommit mode.
        `commit` and `rollback` have no effect in this mode.

      * `LEGACY_TRANSACTION_CONTROL`:
        Pre-Python 3.12 (non-`249`-compliant) transaction control.
        See `isolation_level` for more details.

        This is currently the default value of `autocommit`.

      Changing `autocommit` to `False` will open a new transaction,
      and changing it to `True` will commit any pending transaction.

      See `sqlite3-transaction-control-autocommit` for more details.

      **Note:**

         The `isolation_level` attribute has no effect unless
         `autocommit` is `LEGACY_TRANSACTION_CONTROL`.

      New in version 3.12

   **`in_transaction`**

      This read-only attribute corresponds to the low-level SQLite
      autocommit mode.

      `True` if a transaction is active, `False` otherwise.

      New in version 3.2

   **`isolation_level`**

      Controls the `legacy transaction handling mode` of `sqlite3`.
      If set to `None`, transactions are never implicitly opened.
      If set to one of `"DEFERRED"`, `"IMMEDIATE"`, or `"EXCLUSIVE"`,
      corresponding to the underlying SQLite transaction behaviour,
      `implicit transaction management` is performed.

      If not overridden by the *isolation_level* parameter of `connect`,
      the default is `""`, which is an alias for `"DEFERRED"`.

      **Note:**

         Using `autocommit` to control transaction handling is
         recommended over using `isolation_level`.
         `isolation_level` has no effect unless `autocommit` is
         set to `LEGACY_TRANSACTION_CONTROL` (the default).

   **`row_factory`**

      The initial `Cursor.row_factory`
      for `Cursor` objects created from this connection.
      Assigning to this attribute does not affect the `row_factory`
      of existing cursors belonging to this connection, only new ones.
      Is `None` by default,
      meaning each row is returned as a `tuple`.

      See `sqlite3-howto-row-factory` for more details.

      Changed in version 3.16
         Deleting the `row_factory` attribute is no longer allowed.

   **`text_factory`**

      A `callable` that accepts a `bytes` parameter
      and returns a text representation of it.
      The callable is invoked for SQLite values with the `TEXT` data type.
      By default, this attribute is set to `str`.

      See `sqlite3-howto-encoding` for more details.

      Changed in version 3.16
         Deleting the `text_factory` attribute is no longer allowed.

   **`total_changes`**

      Return the total number of database rows that have been modified, inserted, or
      deleted since the database connection was opened.

   **`changes`**

      Return the number of database rows that were modified, inserted, or
      deleted by the most recently completed `INSERT`, `UPDATE`, or
      `DELETE` statement on this connection.
      Statements other than `INSERT`, `UPDATE`, or `DELETE`,
      such as `SELECT`, leave the value unchanged.
      An `UPDATE` or `DELETE` that matches no rows sets the value to zero.
      See the SQLite changes() documentation for details.

      New in version next

### Cursor objects

   A `Cursor` object represents a database cursor
   which is used to execute SQL statements,
   and manage the context of a fetch operation.
   Cursors are created using `Connection.cursor`,
   or by using any of the `connection shortcut methods`.

   Cursor objects are `iterators`,
   meaning that if you `Cursor.execute` a `SELECT` query,
   you can simply iterate over the cursor to fetch the resulting rows:

      import sqlite3
      con = sqlite3.connect(":memory:", isolation_level=None)
      cur = con.execute("CREATE TABLE data(t)")
      cur.execute("INSERT INTO data VALUES(1)")

```python
for row in cur.execute("SELECT t FROM data"):
    print(row)
```

      :hide:

      (1,)

**`Cursor`**

   A `Cursor` instance has the following attributes and methods.

   **`execute(sql, parameters=(), /)`**

      Execute a single SQL statement,
      optionally binding Python values using
      `placeholders`.

      :param str sql:
         A single SQL statement.

      :param parameters:
         Python values to bind to placeholders in *sql*.
         A `dict` if named placeholders are used.
         A `sequence` if unnamed placeholders are used.
         See `sqlite3-placeholders`.
      :type parameters: `dict` | `sequence`

      :raises ProgrammingError:
         When *sql* contains more than one SQL statement.
         When `named placeholders` are used
         and *parameters* is a sequence instead of a `dict`.

      If `Connection.autocommit` is
      `LEGACY_TRANSACTION_CONTROL`,
      `Connection.isolation_level` is not `None`,
      *sql* is an `INSERT`, `UPDATE`, `DELETE`, or `REPLACE` statement,
      and there is no open transaction,
      a transaction is implicitly opened before executing *sql*.

      Changed in version 3.14

         `ProgrammingError` is emitted if
         `named placeholders` are used
         and *parameters* is a sequence instead of a `dict`.

      Use `executescript` to execute multiple SQL statements.

   **`executemany(sql, parameters, /)`**

      For every item in *parameters*,
      repeatedly execute the `parameterized`
      `DML (Data Manipulation Language)` SQL statement *sql*.

      Uses the same implicit transaction handling as `Cursor.execute`.

      :param str sql:
         A single SQL DML statement.

      :param parameters:
         An `iterable` of parameters to bind with
         the placeholders in *sql*.
         See `sqlite3-placeholders`.
      :type parameters: `iterable`

      :raises ProgrammingError:
         When *sql* contains more than one SQL statement
         or is not a DML statement,
         When `named placeholders` are used
         and the items in *parameters* are sequences instead of `dict`\s.

      Example:

```python
rows = [
    ("row1",),
    ("row2",),
]
# cur is an sqlite3.Cursor object
cur.executemany("INSERT INTO data VALUES(?)", rows)
```

         con.close()

      **Note:**

         Any resulting rows are discarded,
         including DML statements with RETURNING clauses.

      Changed in version 3.14

         `ProgrammingError` is emitted if
         `named placeholders` are used
         and the items in *parameters* are sequences
         instead of `dict`\s.

   **`executescript(sql_script, /)`**

      Execute the SQL statements in *sql_script*.
      If the `Connection.autocommit` is
      `LEGACY_TRANSACTION_CONTROL`
      and there is a pending transaction,
      an implicit `COMMIT` statement is executed first.
      No other implicit transaction control is performed;
      any transaction control must be added to *sql_script*.

      *sql_script* must be a `string`.

      Example:

```python
# cur is an sqlite3.Cursor object
cur.executescript("""
    BEGIN;
    CREATE TABLE person(firstname, lastname, age);
    CREATE TABLE book(title, author, published);
    CREATE TABLE publisher(name, address);
    COMMIT;
""")
```

   **`fetchone()`**

      If `Cursor.row_factory` is `None`,
      return the next row query result set as a `tuple`.
      Else, pass it to the row factory and return its result.
      Return `None` if no more data is available.

   **`fetchmany(size=cursor.arraysize)`**

      Return the next set of rows of a query result as a `list`.
      Return an empty list if no more rows are available.

      The number of rows to fetch per call is specified by the *size* parameter.
      If *size* is not given, `arraysize` determines the number of rows
      to be fetched.
      If fewer than *size* rows are available,
      as many rows as are available are returned.

      Note there are performance considerations involved with the *size* parameter.
      For optimal performance, it is usually best to use the arraysize attribute.
      If the *size* parameter is used, then it is best for it to retain the same
      value from one `fetchmany` call to the next.

      Changed in version 3.15
         Negative *size* values are rejected by raising `ValueError`.

   **`fetchall()`**

      Return all (remaining) rows of a query result as a `list`.
      Return an empty list if no rows are available.
      Note that the `arraysize` attribute can affect the performance of
      this operation.

   **`close()`**

      Close the cursor now (rather than whenever `__del__` is called).

      The cursor will be unusable from this point forward; a `ProgrammingError`
      exception will be raised if any operation is attempted with the cursor.

   **`setinputsizes(sizes, /)`**

      Required by the DB-API. Does nothing in `sqlite3`.

   **`setoutputsize(size, column=None, /)`**

      Required by the DB-API. Does nothing in `sqlite3`.

   **`arraysize`**

      Read/write attribute that controls the number of rows returned by `fetchmany`.
      The default value is 1 which means a single row would be fetched per call.

      Changed in version 3.15
         Negative values are rejected by raising `ValueError`.

   **`connection`**

      Read-only attribute that provides the SQLite database `Connection`
      belonging to the cursor.  A `Cursor` object created by
      calling `con.cursor()` will have a
      `connection` attribute that refers to *con*:

```python
>>> con = sqlite3.connect(":memory:")
>>> cur = con.cursor()
>>> cur.connection == con
True
>>> con.close()
```

   **`description`**

      Read-only attribute that provides the column names of the last query. To
      remain compatible with the Python DB API, it returns a 7-tuple for each
      column where the last six items of each tuple are `None`.

      It is set for `SELECT` statements without any matching rows as well.

   **`lastrowid`**

      Read-only attribute that provides the row id of the last inserted row. It
      is only updated after successful `INSERT` or `REPLACE` statements
      using the `execute` method.  For other statements, after
      `executemany` or `executescript`, or if the insertion failed,
      the value of `lastrowid` is left unchanged.  The initial value of
      `lastrowid` is `None`.

      **Note:**
         Inserts into `WITHOUT ROWID` tables are not recorded.

      Changed in version 3.6
         Added support for the `REPLACE` statement.

   **`rowcount`**

      Read-only attribute that provides the number of modified rows for
      `INSERT`, `UPDATE`, `DELETE`, and `REPLACE` statements;
      is `-1` for other statements,
      including `CTE (Common Table Expression)` queries.
      It is only updated by the `execute` and `executemany` methods,
      after the statement has run to completion.
      This means that any resulting rows must be fetched in order for
      `rowcount` to be updated.

   **`row_factory`**

      Control how a row fetched from this `Cursor` is represented.
      If `None`, a row is represented as a `tuple`.
      Can be set to the included `sqlite3.Row`;
      or a `callable` that accepts two arguments,
      a `Cursor` object and the `tuple` of row values,
      and returns a custom object representing an SQLite row.

      Defaults to what `Connection.row_factory` was set to
      when the `Cursor` was created.
      Assigning to this attribute does not affect
      `Connection.row_factory` of the parent connection.

      See `sqlite3-howto-row-factory` for more details.

      Changed in version 3.16
         Deleting the `row_factory` attribute is no longer allowed.

### Row objects

**`Row`**

   A `Row` instance serves as a highly optimized
   `Connection.row_factory` for `Connection` objects.
   It supports iteration, equality testing, `len`,
   and `mapping` access by column name and index.

   Two `Row` objects compare equal
   if they have identical column names and values.

   See `sqlite3-howto-row-factory` for more details.

   **`keys`**

      Return a `list` of column names as `strings`.
      Immediately after a query,
      it is the first member of each tuple in `Cursor.description`.

   Changed in version 3.5
      Added support of slicing.

### Blob objects

**`Blob`**

   New in version 3.11

   Changed in version 3.16
      `Blob` now supports negative-step slices
      (e.g. `blob[9:0:-2]`) for both reading and writing.

   A `Blob` instance is a `file-like object`
   that can read and write data in an SQLite `BLOB (Binary Large OBject)`.
   Call `len(blob)` to get the size (number of bytes) of the blob.
   Use indices and `slices` for direct access to the blob data.

   Use the `Blob` as a `context manager` to ensure that the blob
   handle is closed after use.

```python
con = sqlite3.connect(":memory:")
con.execute("CREATE TABLE test(blob_col blob)")
con.execute("INSERT INTO test(blob_col) VALUES(zeroblob(13))")

# Write to our blob, using two write operations:
with con.blobopen("test", "blob_col", 1) as blob:
    blob.write(b"hello, ")
    blob.write(b"world.")
    # Modify the first and last bytes of our blob
    blob[0] = ord("H")
    blob[-1] = ord("!")

# Read the contents of our blob
with con.blobopen("test", "blob_col", 1) as blob:
    greeting = blob.read()

print(greeting)  # outputs "b'Hello, world!'"
con.close()
```

      :hide:

      b'Hello, world!'

   **`close()`**

      Close the blob.

      The blob will be unusable from this point onward.  An
      `sqlite3.Error` (or subclass) exception will be raised if any
      further operation is attempted with the blob.

   **`read(length=-1, /)`**

      Read *length* bytes of data from the blob at the current offset position.
      If the end of the blob is reached, the data up to
      `EOF (End of File)` will be returned.  When *length* is not
      specified, or is negative, `Blob.read` will read until the end of
      the blob.

   **`write(data, /)`**

      Write *data* to the blob at the current offset.  This function cannot
      change the blob length.  Writing beyond the end of the blob will raise
      `ValueError`.

   **`tell()`**

      Return the current access position of the blob.

   **`seek(offset, origin=os.SEEK_SET, /)`**

      Set the current access position of the blob to *offset*.  The *origin*
      argument defaults to `os.SEEK_SET` (absolute blob positioning).
      Other values for *origin* are `os.SEEK_CUR` (seek relative to the
      current position) and `os.SEEK_END` (seek relative to the blob’s
      end).

### PrepareProtocol objects

**`PrepareProtocol`**

   The PrepareProtocol type's single purpose is to act as a `246` style
   adaption protocol for objects that can `adapt themselves` to `native SQLite types`.

### Exceptions

The exception hierarchy is defined by the DB-API 2.0 (`249`).

**`Warning`**

   This exception is not currently raised by the `sqlite3` module,
   but may be raised by applications using `sqlite3`,
   for example if a user-defined function truncates data while inserting.
   `Warning` is a subclass of `Exception`.

**`Error`**

   The base class of the other exceptions in this module.
   Use this to catch all errors with one single `except` statement.
   `Error` is a subclass of `Exception`.

   If the exception originated from within the SQLite library,
   the following two attributes are added to the exception:

   **`sqlite_errorcode`**

      The numeric error code from the
      [SQLite API](https://sqlite.org/rescode.html)

      New in version 3.11

   **`sqlite_errorname`**

      The symbolic name of the numeric error code
      from the [SQLite API](https://sqlite.org/rescode.html)

      New in version 3.11

**`InterfaceError`**

   Exception raised for misuse of the low-level SQLite C API.
   In other words, if this exception is raised, it probably indicates a bug in the
   `sqlite3` module.
   `InterfaceError` is a subclass of `Error`.

**`DatabaseError`**

   Exception raised for errors that are related to the database.
   This serves as the base exception for several types of database errors.
   It is only raised implicitly through the specialised subclasses.
   `DatabaseError` is a subclass of `Error`.

**`DataError`**

   Exception raised for errors caused by problems with the processed data,
   like numeric values out of range, and strings which are too long.
   `DataError` is a subclass of `DatabaseError`.

**`OperationalError`**

   Exception raised for errors that are related to the database's operation,
   and not necessarily under the control of the programmer.
   For example, the database path is not found,
   or a transaction could not be processed.
   `OperationalError` is a subclass of `DatabaseError`.

**`IntegrityError`**

   Exception raised when the relational integrity of the database is affected,
   e.g. a foreign key check fails.  It is a subclass of `DatabaseError`.

**`InternalError`**

   Exception raised when SQLite encounters an internal error.
   If this is raised, it may indicate that there is a problem with the runtime
   SQLite library.
   `InternalError` is a subclass of `DatabaseError`.

**`ProgrammingError`**

   Exception raised for `sqlite3` API programming errors,
   for example supplying the wrong number of bindings to a query,
   or trying to operate on a closed `Connection`.
   `ProgrammingError` is a subclass of `DatabaseError`.

**`NotSupportedError`**

   Exception raised in case a method or database API is not supported by the
   underlying SQLite library. For example, setting *deterministic* to
   `True` in `Connection.create_function`, if the underlying SQLite library
   does not support deterministic functions.
   `NotSupportedError` is a subclass of `DatabaseError`.

### SQLite and Python types

SQLite natively supports the following types: `NULL`, `INTEGER`,
`REAL`, `TEXT`, `BLOB`.

The following Python types can thus be sent to SQLite without any problem:

+-------------------------------+-------------+
| Python type                   | SQLite type |
+===============================+=============+
| `None`                      | `NULL`    |
+-------------------------------+-------------+
| `int`                  | `INTEGER` |
+-------------------------------+-------------+
| `float`                | `REAL`    |
+-------------------------------+-------------+
| `str`                  | `TEXT`    |
+-------------------------------+-------------+
| `bytes`                | `BLOB`    |
+-------------------------------+-------------+

This is how SQLite types are converted to Python types by default:

+-------------+----------------------------------------------+
| SQLite type | Python type                                  |
+=============+==============================================+
| `NULL`    | `None`                                     |
+-------------+----------------------------------------------+
| `INTEGER` | `int`                                 |
+-------------+----------------------------------------------+
| `REAL`    | `float`                               |
+-------------+----------------------------------------------+
| `TEXT`    | depends on `Connection.text_factory`, |
|             | `str` by default                      |
+-------------+----------------------------------------------+
| `BLOB`    | `bytes`                               |
+-------------+----------------------------------------------+

The type system of the `sqlite3` module is extensible in two ways: you can
store additional Python types in an SQLite database via
`object adapters`,
and you can let the `sqlite3` module convert SQLite types to
Python types via `converters`.

### Default adapters and converters (deprecated)

**Note:**

   The default adapters and converters are deprecated as of Python 3.12.
   Instead, use the `sqlite3-adapter-converter-recipes`
   and tailor them to your needs.

The deprecated default adapters and converters consist of:

* An adapter for `datetime.date` objects to `strings` in
  ISO 8601 format.
* An adapter for `datetime.datetime` objects to strings in
  ISO 8601 format.
* A converter for `declared` "date" types to
  `datetime.date` objects.
* A converter for declared "timestamp" types to
  `datetime.datetime` objects.
  Fractional parts will be truncated to 6 digits (microsecond precision).

**Note:**

   The default "timestamp" converter ignores UTC offsets in the database and
   always returns a naive `datetime.datetime` object. To preserve UTC
   offsets in timestamps, either leave converters disabled, or register an
   offset-aware converter with `register_converter`.

Deprecated since version 3.12

### Command-line interface

The `sqlite3` module can be invoked as a script,
using the interpreter's `-m` switch,
in order to provide a simple SQLite shell.
The argument signature is as follows:

```python
python -m sqlite3 [-h] [-v] [filename] [sql]
```

Type `.quit` or CTRL-D to exit the shell.

**`-h, --help`**

   Print CLI help.

**`-v, --version`**

   Print underlying SQLite library version.

New in version 3.12

---
Source: Python documentation, https://docs.python.org/3/library/sqlite3.html. Licence: PSF License 2, examples 0BSD.
