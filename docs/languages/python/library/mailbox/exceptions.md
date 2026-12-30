# mailbox --- Manipulate mailboxes in various formats: Exceptions

The following exception classes are defined in the `mailbox` module:

**`Error()`**

   The base class for all other module-specific exceptions.

**`NoSuchMailboxError()`**

   Raised when a mailbox is expected but is not found, such as when instantiating a
   `Mailbox` subclass with a path that does not exist (and with the *create*
   parameter set to `False`), or when opening a folder that does not exist.

**`NotEmptyError()`**

   Raised when a mailbox is not empty but is expected to be, such as when deleting
   a folder that contains messages.

**`ExternalClashError()`**

   Raised when some mailbox-related condition beyond the control of the program
   causes it to be unable to proceed, such as when failing to acquire a lock that
   another program already holds, or when a uniquely generated file name
   already exists.

**`FormatError()`**

   Raised when the data in a file cannot be parsed, such as when an `MH`
   instance attempts to read a corrupted `.mh_sequences` file.

---
Source: Python documentation, https://docs.python.org/3/library/mailbox.html. Licence: PSF License 2, examples 0BSD.
