# go command: Limitations

As mentioned above, the go command is not a general-purpose build
tool.
In particular, it does not have any facility for generating Go
source files during a build, although it does provide
`go`
`generate`,
which can automate the creation of Go files before the build.
For more advanced build setups, you may need to write a
makefile (or a configuration file for the build tool of your choice)
to run whatever tool creates the Go files and then check those generated source files
into your repository. This is more work for you, the package author,
but it is significantly less work for your users, who can use
"`go get`" without needing to obtain and build
any additional tools.

---
Source: The Go project, https://go.dev/doc/articles/go_command. Licence: BSD 3-Clause, text CC BY 4.0.
