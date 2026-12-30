# json --- JSON encoder and decoder: Exceptions

**`JSONDecodeError(msg, doc, pos)`**

   Subclass of `ValueError` with the following additional attributes:

   **`msg`**

      The unformatted error message.

   **`doc`**

      The JSON document being parsed.

   **`pos`**

      The start index of *doc* where parsing failed.

   **`lineno`**

      The line corresponding to *pos*.

   **`colno`**

      The column corresponding to *pos*.

   New in version 3.5

---
Source: Python documentation, https://docs.python.org/3/library/json.html. Licence: PSF License 2, examples 0BSD.
