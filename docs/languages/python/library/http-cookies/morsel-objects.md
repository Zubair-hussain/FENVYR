# http.cookies --- HTTP state management: Morsel Objects

**`Morsel`**

   Abstract a key/value pair, which has some `2109` attributes.

   Morsels are dictionary-like objects, whose set of keys is constant --- the valid
   `2109` attributes, which are:

     **`expires`**

                    path
                    comment
                    domain
                    max-age
                    secure
                    version
                    httponly
                    samesite
                    partitioned

   The attribute `httponly` specifies that the cookie is only transferred
   in HTTP requests, and is not accessible through JavaScript. This is intended
   to mitigate some forms of cross-site scripting.

   The attribute `samesite` controls when the browser sends the cookie with
   cross-site requests. This helps to mitigate CSRF attacks. Valid values are
   "Strict" (only sent with same-site requests), "Lax" (sent with same-site
   requests and top-level navigations), and "None" (sent with same-site and
   cross-site requests). When using "None", the "secure" attribute must also
   be set, as required by modern browsers.

   The attribute `partitioned` indicates to user agents that these
   cross-site cookies *should* only be available in the same top-level context
   that the cookie was first set in. For this to be accepted by the user agent,
   you **must** also set `Secure`.

   In addition, it is recommended to use the `__Host-` prefix when setting
   partitioned cookies to make them bound to the hostname and not the
   registrable domain. Read
   CHIPS (Cookies Having Independent Partitioned State)
   for full details and examples.

   The keys are case-insensitive and their default value is `''`.

   Changed in version 3.5
      `__eq__` now takes `Morsel.key` and `Morsel.value`
      into account.

   Changed in version 3.7
      Attributes `Morsel.key`, `Morsel.value` and
      `Morsel.coded_value` are read-only.  Use `Morsel.set` for
      setting them.

   Changed in version 3.8
      Added support for the `samesite` attribute.

   Changed in version 3.14
      Added support for the `partitioned` attribute.

   Changed in version 3.16
      `__setitem__` and `__ior__` now raise `CookieError` if
      a value string for any attribute except `comment` contains the
      reserved separator character `;`. (If `comment` contains `;`
      it will be escaped in the output.)

**`Morsel.value`**

   The value of the cookie.

**`Morsel.coded_value`**

   The encoded value of the cookie --- this is what should be sent.

**`Morsel.key`**

   The name of the cookie.

**`Morsel.set(key, value, coded_value)`**

   Set the *key*, *value* and *coded_value* attributes.

**`Morsel.isReservedKey(K)`**

   Whether *K* is a member of the set of keys of a `Morsel`.

**`Morsel.output(attrs=None, header='Set-Cookie:')`**

   Return a string representation of the Morsel, suitable to be sent as an HTTP
   header. By default, all the attributes are included, unless *attrs* is given, in
   which case it should be a list of attributes to use. *header* is by default
   `"Set-Cookie:"`.

**`Morsel.js_output(attrs=None)`**

   Return an embeddable JavaScript snippet, which, if run on a browser which
   supports JavaScript, will act the same as if the HTTP header was sent.

   The meaning for *attrs* is the same as in `output`.

      This method generates a JavaScript snippet to set cookies in the browser,
      which is no longer considered a standard or recommended approach.
      Use `http.cookies.Morsel.output` instead to generate HTTP
      headers.

**`Morsel.OutputString(attrs=None)`**

   Return a string representing the Morsel, without any surrounding HTTP or
   JavaScript.

   The meaning for *attrs* is the same as in `output`.

**`Morsel.update(values)`**

   Update the values in the Morsel dictionary with the values in the dictionary
   *values*.  Raise an error if any of the keys in the *values* dict is not a
   valid `2109` attribute.

   Changed in version 3.5
      an error is raised for invalid keys.

   Changed in version 3.16
      `CookieError` is now raised if a value string for any attribute
      except `comment` contains the reserved separator character `;`.
      (If `comment` contains `;` it will be escaped in the output.)

**`Morsel.copy(value)`**

   Return a shallow copy of the Morsel object.

   Changed in version 3.5
      return a Morsel object instead of a dict.

**`Morsel.setdefault(key, value=None)`**

   Raise an error if key is not a valid `2109` attribute, otherwise
   behave the same as `dict.setdefault`.

   Changed in version 3.16
      `CookieError` is now raised if the value string for any attribute
      except `comment` contains the reserved separator character `;`.
      (If `comment` contains `;` it will be escaped in the output.)

---
Source: Python documentation, https://docs.python.org/3/library/http.cookies.html. Licence: PSF License 2, examples 0BSD.
