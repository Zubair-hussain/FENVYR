# codecs --- Codec registry and base classes: encodings.idna --- Internationalized Domain Names in Applications

**`encodings.idna`**

This module implements `3490` (Internationalized Domain Names in
Applications) and `3491` (Nameprep: A Stringprep Profile for
Internationalized Domain Names (IDN)). It builds upon the `punycode` encoding
and `stringprep`.

If you need the IDNA 2008 standard from `5891` and `5895`, use the
third-party `idna` module.

These RFCs together define a protocol to support non-ASCII characters in domain
names. A domain name containing non-ASCII characters (such as
`www.Alliancefrançaise.nu`) is converted into an ASCII-compatible encoding
(ACE, such as `www.xn--alliancefranaise-npb.nu`). The ACE form of the domain
name is then used in all places where arbitrary characters are not allowed by
the protocol, such as DNS queries, HTTP `Host` fields, and so
on. This conversion is carried out in the application; if possible invisible to
the user: The application should transparently convert Unicode domain labels to
IDNA on the wire, and convert back ACE labels to Unicode before presenting them
to the user.

Python supports this conversion in several ways:  the `idna` codec performs
conversion between Unicode and ACE, separating an input string into labels
based on the separator characters defined in `section 3.1 of RFC 3490`
and converting each label to ACE as required, and conversely separating an input
byte string into labels based on the `.` separator and converting any ACE
labels found into unicode. Furthermore, the `socket` module
transparently converts Unicode host names to ACE, so that applications need not
be concerned about converting host names themselves when they pass them to the
socket module. On top of that, modules that have host names as function
parameters, such as `http.client` and `ftplib`, accept Unicode host
names (`http.client` then also transparently sends an IDNA hostname in the
`Host` field if it sends that field at all).

When receiving host names from the wire (such as in reverse name lookup), no
automatic conversion to Unicode is performed: applications wishing to present
such host names to the user should decode them to Unicode.

The module `encodings.idna` also implements the nameprep procedure, which
performs certain normalizations on host names, to achieve case-insensitivity of
international domain names, and to unify similar characters. The nameprep
functions can be used directly if desired.

**`nameprep(label, *, limit=None)`**

   Return the nameprepped version of *label*. The implementation currently assumes
   query strings, so `AllowUnassigned` is true.

   Raise `UnicodeEncodeError` if the nameprep algorithm emits an error.

   If the *limit* argument is given, it should be set to the maximum size
   of an encoded A-label (that is, 63 for IDNA).
   `nameprep` will raise `UnicodeEncodeError` if the label is
   **much** larger than *limit*.
   Note that this is only a rough check meant to skip expensive processing
   of extremely large input; the caller should check any exact
   limits separately.

   **Warning:**

      For backwards compatibility, label size is unlimited by default.
      This may cause issues when processing the result with the
      `punycode` encoding, whose algorithms scale poorly.

   Changed in version 3.16

      Added the *limit* parameter.

**`ToASCII(label)`**

   Convert a label to ASCII, as specified in `3490`. `UseSTD3ASCIIRules` is
   assumed to be false.

**`ToUnicode(label)`**

   Convert a label to Unicode, as specified in `3490`.

---
Source: Python documentation, https://docs.python.org/3/library/codecs.html. Licence: PSF License 2, examples 0BSD.
