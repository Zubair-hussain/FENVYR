# hashlib --- Secure hashes and message digests: Constructors

**`new(name[, data], *, usedforsecurity=True)`**

   Is a generic constructor that takes the string *name* of the desired
   algorithm as its first parameter.  It also exists to allow access to the
   above listed hashes as well as any other algorithms that your OpenSSL
   library may offer.

Using `new` with an algorithm name:

   >>> h = hashlib.new('sha256')
   >>> h.update(b"Nobody inspects the spammish repetition")
   >>> h.hexdigest()
   '031edd7d41651593c5fe5c006fa5752b37fddff7bc4e843aa6af0c950f4b9406'

**`md5([, data], *, usedforsecurity=True)`**

**`sha1([, data], *, usedforsecurity=True)`**

**`sha224([, data], *, usedforsecurity=True)`**

**`sha256([, data], *, usedforsecurity=True)`**

**`sha384([, data], *, usedforsecurity=True)`**

**`sha512([, data], *, usedforsecurity=True)`**

**`sha3_224([, data], *, usedforsecurity=True)`**

**`sha3_256([, data], *, usedforsecurity=True)`**

**`sha3_384([, data], *, usedforsecurity=True)`**

**`sha3_512([, data], *, usedforsecurity=True)`**

Named constructors such as these are faster than passing an algorithm name to
`new`.

---
Source: Python documentation, https://docs.python.org/3/library/hashlib.html. Licence: PSF License 2, examples 0BSD.
