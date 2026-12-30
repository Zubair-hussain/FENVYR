# email.parser: Parsing email messages

**`email.parser`**

**Source code:** `Lib/email/parser.py`

--------------

Message object structures can be created in one of two ways: they can be
created from whole cloth by creating an `email.message.EmailMessage`
object, adding headers using the dictionary interface, and adding payload(s)
using `email.message.EmailMessage.set_content` and related methods, or
they can be created by parsing a serialized representation of the email
message.

The `email` package provides a standard parser that understands most email
document structures, including MIME documents.  You can pass the parser a
bytes, string or file object, and the parser will return to you the root
`email.message.EmailMessage` instance of the object structure.  For
simple, non-MIME messages the payload of this root object will likely be a
string containing the text of the message.  For MIME messages, the root object
will return `True` from its `email.message.EmailMessage.is_multipart`
method, and the subparts can be accessed via the payload manipulation methods,
such as `email.message.EmailMessage.get_body`,
`email.message.EmailMessage.iter_parts`, and
`email.message.EmailMessage.walk`.

There are actually two parser interfaces available for use, the `Parser`
API and the incremental `FeedParser` API.  The `Parser` API is
most useful if you have the entire text of the message in memory, or if the
entire message lives in a file on the file system.  `FeedParser` is more
appropriate when you are reading the message from a stream which might block
waiting for more input (such as reading an email message from a socket).  The
`FeedParser` can consume and parse the message incrementally, and only
returns the root object when you close the parser.

Note that the parser can be extended in limited ways, and of course you can
implement your own parser completely from scratch.  All of the logic that
connects the `email` package's bundled parser and the
`email.message.EmailMessage` class is embodied in the `email.policy.Policy`
class, so a custom parser can create message object trees any way it finds
necessary by implementing custom versions of the appropriate `Policy`
methods.

---
Source: Python documentation, https://docs.python.org/3/library/email.parser.html. Licence: PSF License 2, examples 0BSD.
