# Introduction to Go 1.3: Changes to the memory model

The Go 1.3 memory model [adds a new rule](https://codereview.appspot.com/75130045)
concerning sending and receiving on buffered channels,
to make explicit that a buffered channel can be used as a simple
semaphore, using a send into the
channel to acquire and a receive from the channel to release.
This is not a language change, just a clarification about an expected property of communication.

---
Source: The Go project, https://go.dev/doc/go1.3. Licence: BSD 3-Clause, text CC BY 4.0.
