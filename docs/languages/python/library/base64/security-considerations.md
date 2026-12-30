# base64 --- Base16, Base32, Base64, Base85 Data Encodings: Security Considerations

A new security considerations section was added to `4648` (section 12); it's
recommended to review the security section for any code deployed to production.

**See also:**

   Module `binascii`
      Support module containing ASCII-to-binary and binary-to-ASCII conversions.

   `1521` - MIME (Multipurpose Internet Mail Extensions) Part One: Mechanisms for Specifying and Describing the Format of Internet Message Bodies
      Section 5.2, "Base64 Content-Transfer-Encoding," provides the definition of the
      base64 encoding.

   [ISO 32000-2 Portable document format - Part 2: PDF 2.0](https://pdfa.org/resource/iso-32000-2/)
      Section 7.4.3, "ASCII85Decode Filter," provides the definition
      of the Ascii85 encoding used in PDF and PostScript, including
      the output character set and the details of data length preservation
      using zero-padding and partial output groups.

   [ZeroMQ RFC 32/Z85](https://rfc.zeromq.org/spec/32/)
      The "Formal Specification" section provides the character set used in Z85.

---
Source: Python documentation, https://docs.python.org/3/library/base64.html. Licence: PSF License 2, examples 0BSD.
