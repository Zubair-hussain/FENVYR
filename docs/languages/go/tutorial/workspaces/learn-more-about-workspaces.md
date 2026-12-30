# Tutorial: Getting started with multi-module workspaces: Learn more about workspaces

The `go` command has a couple of subcommands for working with workspaces in addition to `go work init` which
   we saw earlier in the tutorial:

   - `go work use [-r] [dir]` adds a `use` directive to the `go.work` file for `dir`,
   if it exists, and removes the `use` directory if the argument directory doesn't exist. The `-r`
   flag examines subdirectories of `dir` recursively.
   - `go work edit` edits the `go.work` file similarly to `go mod edit`
   - `go work sync` syncs dependencies from the workspace's build list into each of the workspace modules.

   See [Workspaces](/ref/mod#workspaces) in the Go Modules Reference for more detail on
   workspaces and `go.work` files.

---
Source: The Go project, https://go.dev/doc/tutorial/workspaces. Licence: BSD 3-Clause, text CC BY 4.0.
