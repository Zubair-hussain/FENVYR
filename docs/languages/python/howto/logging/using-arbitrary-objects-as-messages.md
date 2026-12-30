# Logging guide: Using arbitrary objects as messages

In the preceding sections and examples, it has been assumed that the message
passed when logging the event is a string. However, this is not the only
possibility. You can pass an arbitrary object as a message, and its
`object.__str__` method will be called when the logging system needs to
convert it to a string representation.

---
Source: Python documentation, https://docs.python.org/3/howto/logging.html. Licence: PSF License 2, examples 0BSD.
