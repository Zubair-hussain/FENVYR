# http --- HTTP modules: HTTP methods

Supported,
[IANA-registered methods](https://www.iana.org/assignments/http-methods/http-methods.xhtml)
available in `http.HTTPMethod` are:

=========== =================================== ==================================================================
Method      Enum Name                           Details
=========== =================================== ==================================================================
`GET`     `GET`                             HTTP Semantics `9110`, Section 9.3.1
`HEAD`    `HEAD`                            HTTP Semantics `9110`, Section 9.3.2
`POST`    `POST`                            HTTP Semantics `9110`, Section 9.3.3
`PUT`     `PUT`                             HTTP Semantics `9110`, Section 9.3.4
`DELETE`  `DELETE`                          HTTP Semantics `9110`, Section 9.3.5
`CONNECT` `CONNECT`                         HTTP Semantics `9110`, Section 9.3.6
`OPTIONS` `OPTIONS`                         HTTP Semantics `9110`, Section 9.3.7
`TRACE`   `TRACE`                           HTTP Semantics `9110`, Section 9.3.8
`PATCH`   `PATCH`                           HTTP/1.1 `5789`
`QUERY`   `QUERY`                           The HTTP QUERY Method `10008`
=========== =================================== ==================================================================

---
Source: Python documentation, https://docs.python.org/3/library/http.html. Licence: PSF License 2, examples 0BSD.
