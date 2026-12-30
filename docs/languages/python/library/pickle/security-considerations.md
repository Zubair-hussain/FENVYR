# pickle --- Python object serialization: Security considerations

`pickle` is not suitable for use with untrusted data.  Other data
serialization formats, like JSON, encode data but do not encode instructions on
how to load that data.  The pickle protocol, by contrast, includes code for the
unpickler to run when reconstituting objects from their pickled format.

Treat unpickling as executing arbitrary code.  A pickled object is a set of
instructions -- a subroutine -- for reconstructing the original object.

Only unpickle data from sources that you control, and ensure that your pickled
data is not susceptible to tampering by malicious actors.  If pickled
data is stored or sent somewhere it could be modified, consider signing
it (for example, with `hmac`) and verifying the signature before unpickling.

Prefer other serialization and deserialization libraries, like `json`, when
you do not need the full capabilities of `pickle`.

---
Source: Python documentation, https://docs.python.org/3/library/pickle.html. Licence: PSF License 2, examples 0BSD.
