# logging --- Logging facility for Python: Formatter Objects

**`Formatter(fmt=None, datefmt=None, style='%', validate=True, *, defaults=None)`**

   Responsible for converting a `LogRecord` to an output string
   to be interpreted by a human or external system.

   :param fmt: A format string in the given *style* for
       the logged output as a whole.
       The possible mapping keys are drawn from the `LogRecord` object's
       `logrecord-attributes`.
       If not specified, `'%(message)s'` is used,
       which is just the logged message.
   :type fmt: str

   :param datefmt: A format string for the date/time portion of the logged output.
       If not specified, the default described in `formatTime` is used.
   :type datefmt: str

   :param style: Can be one of `'%'`, `'{'` or `'$'` and determines
       how the format string will be merged with its data: using one of
       `old-string-formatting` (`%`), `str.format` (`{`)
       or `string.Template` (`$`). This only applies to
       *fmt* (e.g. `'%(message)s'` versus `'{message}'`),
       not to the actual log messages passed to the logging methods.
       However, there are `other ways`
       to use `{`- and `$`-formatting for log messages.
   :type style: str

   :param validate: If `True` (the default), incorrect or mismatched
       *fmt* and *style* will raise a `ValueError`; for example,
       `logging.Formatter('%(asctime)s - %(message)s', style='{')`.
   :type validate: bool

   :param defaults: A dictionary with default values to use in custom fields.
       For example,
       `logging.Formatter('%(ip)s %(message)s', defaults={"ip": None})`
   :type defaults: dict[str, typing.Any]

   Changed in version 3.2
      Added the *style* parameter.

   Changed in version 3.8
      Added the *validate* parameter.

   Changed in version 3.10
      Added the *defaults* parameter.

   **`format(record)`**

      The record's attribute dictionary is used as the operand to a string
      formatting operation. Returns the resulting string. Before formatting the
      dictionary, a couple of preparatory steps are carried out. The *message*
      attribute of the record is computed using *msg* % *args*. If the
      formatting string contains `'(asctime)'`, `formatTime` is called
      to format the event time. If there is exception information, it is
      formatted using `formatException` and appended to the message. Note
      that the formatted exception information is cached in attribute
      *exc_text*. This is useful because the exception information can be
      pickled and sent across the wire, but you should be careful if you have
      more than one `Formatter` subclass which customizes the formatting
      of exception information. In this case, you will have to clear the cached
      value (by setting the *exc_text* attribute to `None`) after a formatter
      has done its formatting, so that the next formatter to handle the event
      doesn't use the cached value, but recalculates it afresh.

      If stack information is available, it's appended after the exception
      information, using `formatStack` to transform it if necessary.

   **`formatTime(record, datefmt=None)`**

      This method should be called from `format` by a formatter which
      wants to make use of a formatted time. This method can be overridden in
      formatters to provide for any specific requirement, but the basic behavior
      is as follows: if *datefmt* (a string) is specified, it is used with
      `time.strftime` to format the creation time of the
      record. Otherwise, the format '%Y-%m-%d %H:%M:%S,uuu' is used, where the
      uuu part is a millisecond value and the other letters are as per the
      `time.strftime` documentation.  An example time in this format is
      `2003-01-23 00:29:50,411`.  The resulting string is returned.

      This function uses a user-configurable function to convert the creation
      time to a tuple. By default, `time.localtime` is used; to change
      this for a particular formatter instance, set the `converter` attribute
      to a function with the same signature as `time.localtime` or
      `time.gmtime`. To change it for all formatters, for example if you
      want all logging times to be shown in GMT, set the `converter`
      attribute in the `Formatter` class.

      Changed in version 3.3
         Previously, the default format was hard-coded as in this example:
         `2010-09-06 22:38:15,292` where the part before the comma is
         handled by a strftime format string (`'%Y-%m-%d %H:%M:%S'`), and the
         part after the comma is a millisecond value. Because strftime does not
         have a format placeholder for milliseconds, the millisecond value is
         appended using another format string, `'%s,%03d'` --- and both of these
         format strings have been hardcoded into this method. With the change,
         these strings are defined as class-level attributes which can be
         overridden at the instance level when desired. The names of the
         attributes are `default_time_format` (for the strftime format string)
         and `default_msec_format` (for appending the millisecond value).

      Changed in version 3.9
         The `default_msec_format` can be `None`.

   **`formatException(exc_info)`**

      Formats the specified exception information (a standard exception tuple as
      returned by `sys.exc_info`) as a string. This default implementation
      just uses `traceback.print_exception`. The resulting string is
      returned.

   **`formatStack(stack_info)`**

      Formats the specified stack information (a string as returned by
      `traceback.print_stack`, but with the last newline removed) as a
      string. This default implementation just returns the input value.

**`BufferingFormatter(linefmt=None)`**

   A base formatter class suitable for subclassing when you want to format a
   number of records. You can pass a `Formatter` instance which you want
   to use to format each line (that corresponds to a single record). If not
   specified, the default formatter (which just outputs the event message) is
   used as the line formatter.

   **`formatHeader(records)`**

      Return a header for a list of *records*. The base implementation just
      returns the empty string. You will need to override this method if you
      want specific behaviour, e.g. to show the count of records, a title or a
      separator line.

   **`formatFooter(records)`**

      Return a footer for a list of *records*. The base implementation just
      returns the empty string. You will need to override this method if you
      want specific behaviour, e.g. to show the count of records or a separator
      line.

   **`format(records)`**

      Return formatted text for a list of *records*. The base implementation
      just returns the empty string if there are no records; otherwise, it
      returns the concatenation of the header, each record formatted with the
      line formatter, and the footer.

---
Source: Python documentation, https://docs.python.org/3/library/logging.html. Licence: PSF License 2, examples 0BSD.
