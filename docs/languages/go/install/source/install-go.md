# Installing Go from source: Install Go

To build the Go distribution, run

```go
$ cd src
$ ./make.bash
```

(To build under Windows use `make.bat`.)

If all goes well, it will finish by printing output like:

```go
---
Installed Go for linux/amd64 in /home/you/go.
Installed commands in /home/you/go/bin.
*** You need to add /home/you/go/bin to your $PATH. ***
```

where the details on the last few lines reflect the operating system,
architecture, and root directory used during the install.

For more information about ways to control the build, see the discussion of
environment variables below.
You can also run `all.bash` (or `all.bat`) to run
important tests for Go, which can take more time than simply building Go.

---
Source: The Go project, https://go.dev/doc/install/source. Licence: BSD 3-Clause, text CC BY 4.0.
