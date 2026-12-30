# mailbox --- Manipulate mailboxes in various formats

**`mailbox`**

**Source code:** `Lib/mailbox.py`

--------------

This module defines two classes, `Mailbox` and `Message`, for
accessing and manipulating on-disk mailboxes and the messages they contain.
`Mailbox` offers a dictionary-like mapping from keys to messages.
`Message` extends the `email.message` module's
`email.message.Message` class with format-specific state and behavior.
Supported mailbox formats are Maildir, mbox, MH, Babyl, and MMDF.

**Warning:**

   The `mailbox` module is designed for use in trusted environments,
   where data from untrusted sources is never passed to the module's API
   calls and only trusted users have access to the filesystems accessible
   to the module.

**See also:**

   Module `email`
      Represent and manipulate messages.

---
Source: Python documentation, https://docs.python.org/3/library/mailbox.html. Licence: PSF License 2, examples 0BSD.
