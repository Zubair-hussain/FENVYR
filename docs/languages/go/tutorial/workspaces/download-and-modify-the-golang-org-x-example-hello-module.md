# Tutorial: Getting started with multi-module workspaces: Download and modify the golang.org/x/example/hello module

In this step, we'll download a copy of the Git repo containing the `golang.org/x/example/hello` module,
   add it to the workspace, and then add a new function to it that we will use from the hello program.

1. Clone the repository

   From the workspace directory, run the `git` command to clone the repository:

   ```
   $ git clone https://go.googlesource.com/example
   Cloning into 'example'...
   remote: Total 165 (delta 27), reused 165 (delta 27)
   Receiving objects: 100% (165/165), 434.18 KiB | 1022.00 KiB/s, done.
   Resolving deltas: 100% (27/27), done.
   ```

2. Add the module to the workspace

   The Git repo was just checked out into `./example`.
   The source code for the `golang.org/x/example/hello` module is in `./example/hello`.
   Add it to the workspace:

   ```
   $ go work use ./example/hello
   ```

   The `go work use` command adds a new module to the go.work file. It will now look like this:

   ```
   go 1.18

   use (
       ./hello
       ./example/hello
   )
   ```

   The workspace now includes both the `example.com/hello` module and the `golang.org/x/example/hello` module,
   which provides the `golang.org/x/example/hello/reverse` package.

   This will allow us to use the new code we will write in our copy of the `reverse` package
   instead of the version of the package in the module cache
   that we downloaded with the `go get` command.

3. Add the new function.

   We'll add a new function to reverse a number to the `golang.org/x/example/hello/reverse` package.

   Create a new file named `int.go` in the `workspace/example/hello/reverse` directory containing the following contents:

   ```
   package reverse

   import "strconv"

   // Int returns the decimal reversal of the integer i.
   func Int(i int) int {
       i, _ = strconv.Atoi(String(strconv.Itoa(i)))
       return i
   }
   ```

4. Modify the hello program to use the function.

   Modify the contents of `workspace/hello/hello.go` to contain the following contents:

   ```
   package main

   import (
       "fmt"

       "golang.org/x/example/hello/reverse"
   )

   func main() {
       fmt.Println(reverse.String("Hello"), reverse.Int(24601))
   }
   ```

#### Run the code in the workspace

   From the workspace directory, run

   ```
   $ go run ./hello
   olleH 10642
   ```

   The Go command finds the `example.com/hello` module specified in the
   command line in the `hello` directory specified by the `go.work`
   file, and similarly resolves the `golang.org/x/example/hello/reverse` import using
   the `go.work` file.

   `go.work` can be used instead of adding [`replace`](/ref/mod#go-mod-file-replace)
   directives to work across multiple modules.

   Since the two modules are in the same workspace it's easy
   to make a change in one module and use it in another.

#### Future step

   Now, to properly release these modules we'd need to make a release of the `golang.org/x/example/hello`
   module, for example at `v0.1.0`. This is usually done by tagging a commit on the module's version
   control repository. See the
   [module release workflow documentation](/doc/modules/release-workflow)
   for more details. Once the release is done, we can increase the requirement on the
   `golang.org/x/example/hello` module in `hello/go.mod`:

   ```
   cd hello
   go get golang.org/x/example/hello@v0.1.0
   ```

   That way, the `go` command can properly resolve the modules outside the workspace.

---
Source: The Go project, https://go.dev/doc/tutorial/workspaces. Licence: BSD 3-Clause, text CC BY 4.0.
