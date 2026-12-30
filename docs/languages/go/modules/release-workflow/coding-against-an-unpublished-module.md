# Module release and versioning workflow: Coding against an unpublished module

When you begin developing a module or a new version of a module, you won't yet
have published it. Before you publish a module, you won't be able to use Go
commands to add the module as a dependency. Instead, at first, when writing
client code in a different module that calls functions in the unpublished
module, you'll need to reference a copy of the module on the local file system.

You can reference a module locally from the client module's go.mod file by using
the `replace` directive in the client module's go.mod file. For more
information, see in [Requiring module code in a local
directory](managing-dependencies#local_directory).

---
Source: The Go project, https://go.dev/doc/modules/release-workflow. Licence: BSD 3-Clause, text CC BY 4.0.
