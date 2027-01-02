# Safety

[Documentation](../README.md) · How it works

- The engine makes no network requests except to the language model on `127.0.0.1`, to GitHub for the text of a skill the first time you call it, and to the cloud models if you connected them. The model server on this computer uses a random port and a random key. Tools it runs for you, such as `cargo`, can download your project's dependencies.
- The interface goes online for three things: services the user connected, the pages opened in the browser panel, and the check for a new version.
- Builds and commands only run in folders you trusted.
- Every request of the app window carries a code of its own: an HMAC-SHA256 over the time, a random number, the address and the hash of its content. The key behind it is new at every start and is never sent, so a code that somebody copies is useless: it works once, for that request only, and for one minute. The app also checks the address on every request, and never treats project text as HTML.
- Control codes are removed from project text before it reaches your terminal.
- Secrets found by the audit are never printed.

[Source of this page: docs/HOW_IT_WORKS.md](https://github.com/Zubair-hussain/FENVYR/blob/main/docs/HOW_IT_WORKS.md)
