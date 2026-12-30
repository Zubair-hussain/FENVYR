# Documentation: Accessing databases

### Tutorial: Accessing a relational database

Introduces the basics of accessing a relational database using Go and the
`database/sql` package in the standard library.

### Accessing relational databases

An overview of Go's data access features.

### Opening a database handle

You use the Go database handle to execute database operations. Once you open a
handle with database connection properties, the handle represents a connection
pool it manages on your behalf.

### Executing SQL statements that don't return data

For SQL operations that might change the database, including SQL
`INSERT`, `UPDATE`, and `DELETE`, you use
`Exec` methods.

### Querying for data

For `SELECT` statements that return data from a query, using the
`Query` or `QueryRow` method.

### Using prepared statements

Defining a prepared statement for repeated use can help your code run a bit
faster by avoiding the overhead of re-creating the statement each time your
code performs the database operation.

### Executing transactions

`sql.Tx` exports methods representing transaction-specific semantics,
including `Commit` and `Rollback`, as well as methods you
use to perform common database operations.

### Canceling in-progress database operations

Using context.Context, you can
have your application's function calls and services stop working early and
return an error when their processing is no longer needed.

### Managing connections

For some advanced programs, you might need to tune connection pool parameters
or work with connections explicitly.

### Avoiding SQL injection risk

You can avoid an SQL injection risk by providing SQL parameter values as
`sql` package function arguments

---
Source: The Go project, https://go.dev/doc/index. Licence: BSD 3-Clause, text CC BY 4.0.
