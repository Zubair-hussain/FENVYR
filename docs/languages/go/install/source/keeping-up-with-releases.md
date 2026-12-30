# Installing Go from source: Keeping up with releases

New releases are announced on the
golang-announce
mailing list.
Each announcement mentions the latest release tag, for instance,
`go1.9`.

To update an existing tree to the latest release, you can run:

```go
$ cd go/src
$ git fetch
$ git checkout <tag>
$ ./all.bash
```

Where `<tag>` is the version string of the release.

---
Source: The Go project, https://go.dev/doc/install/source. Licence: BSD 3-Clause, text CC BY 4.0.
