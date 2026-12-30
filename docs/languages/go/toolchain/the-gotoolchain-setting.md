# Introduction: The GOTOOLCHAIN setting

The `go` command selects the Go toolchain to use based on the `GOTOOLCHAIN` setting.
To find the `GOTOOLCHAIN` setting, the `go` command uses the standard rules for any
Go environment setting:

 - If `GOTOOLCHAIN` is set to a non-empty value in the process environment
   (as queried by [`os.Getenv`](/pkg/os/#Getenv)), the `go` command uses that value.

 - Otherwise, if `GOTOOLCHAIN` is set in the user's environment default file
   (managed with
   [`go env -w` and `go env -u`](/cmd/go/#hdr-Print_Go_environment_information)),
   the `go` command uses that value.

 - Otherwise, if `GOTOOLCHAIN` is set in the bundled Go toolchain's environment
   default file (`$GOROOT/go.env`), the `go` command uses that value.

In standard Go toolchains, the `$GOROOT/go.env` file sets the default `GOTOOLCHAIN=auto`,
but repackaged Go toolchains may change this value.

If the `$GOROOT/go.env` file is missing or does not set a default, the `go` command
assumes `GOTOOLCHAIN=local`.

Running `go env GOTOOLCHAIN` prints the `GOTOOLCHAIN` setting.

---
Source: The Go project, https://go.dev/doc/toolchain. Licence: BSD 3-Clause, text CC BY 4.0.
