# Coverage profiling support for integration tests: Merging

The `merge` subcommand of "`go tool covdata`" can be used to merge together profiles from multiple data directories.

For example, consider a program that runs on both macOS and on Windows.
The author of this program might want to combine coverage profiles from separate
runs on each operating system into a single profile corpus, so as to produce a
cross-platform coverage summary.
For example:

```
$ ls windows_datadir
covcounters.f3833f80c91d8229544b25a855285890.1025623.1667481441036838252
covcounters.f3833f80c91d8229544b25a855285890.1025628.1667481441042785007
covmeta.f3833f80c91d8229544b25a855285890
$ ls macos_datadir
covcounters.b245ad845b5068d116a4e25033b429fb.1025358.1667481440551734165
covcounters.b245ad845b5068d116a4e25033b429fb.1025364.1667481440557770197
covmeta.b245ad845b5068d116a4e25033b429fb
$ ls macos_datadir
$ mkdir merged
$ go tool covdata merge -i=windows_datadir,macos_datadir -o merged
$
```

The merge operation above will combine the data from the specified input directories and write a new set of merged data files to the directory "merged".

---
Source: The Go project, https://go.dev/doc/build-cover. Licence: BSD 3-Clause, text CC BY 4.0.
