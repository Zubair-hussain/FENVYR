# http.server --- HTTP servers: Security considerations

`SimpleHTTPRequestHandler` will follow symbolic links when handling
requests which makes it possible for files outside of the specified directory
to be served.

Methods `BaseHTTPRequestHandler.send_header` and
`BaseHTTPRequestHandler.send_response_only` assume sanitized input
and do not perform input validation such as checking for the presence of CRLF
sequences. Untrusted input may result in HTTP header injection attacks.

Earlier versions of Python did not scrub control characters from the
log messages emitted to stderr from `python -m http.server` or the
default `BaseHTTPRequestHandler` `.log_message`
implementation. This could allow remote clients connecting to your
server to send nefarious control codes to your terminal.

Changed in version 3.12
   Control characters are scrubbed in stderr logs.

---
Source: Python documentation, https://docs.python.org/3/library/http.server.html. Licence: PSF License 2, examples 0BSD.
