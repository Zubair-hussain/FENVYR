# http --- HTTP modules: HTTP status category

New in version 3.12

The enum values have several properties to indicate the HTTP status category:

==================== ======================== ======================================
Property             Indicates that           Details
==================== ======================== ======================================
`is_informational` `100 <= status <= 199` HTTP Semantics `9110`, Section 15
`is_success`       `200 <= status <= 299` HTTP Semantics `9110`, Section 15
`is_redirection`   `300 <= status <= 399` HTTP Semantics `9110`, Section 15
`is_client_error`  `400 <= status <= 499` HTTP Semantics `9110`, Section 15
`is_server_error`  `500 <= status <= 599` HTTP Semantics `9110`, Section 15
==================== ======================== ======================================

   Usage:

```python
>>> from http import HTTPStatus
>>> HTTPStatus.OK.is_success
True
>>> HTTPStatus.OK.is_client_error
False
```

**`HTTPMethod`**

   New in version 3.11

   A subclass of `enum.StrEnum` that defines a set of HTTP methods and descriptions written in English.

   Usage:

```python
>>> from http import HTTPMethod
>>>
>>> HTTPMethod.GET
<HTTPMethod.GET>
>>> HTTPMethod.GET == 'GET'
True
>>> HTTPMethod.GET.value
'GET'
>>> HTTPMethod.GET.description
'Retrieve the target.'
>>> list(HTTPMethod)
[<HTTPMethod.CONNECT>,
 <HTTPMethod.DELETE>,
 <HTTPMethod.GET>,
 <HTTPMethod.HEAD>,
 <HTTPMethod.OPTIONS>,
 <HTTPMethod.PATCH>,
 <HTTPMethod.POST>,
 <HTTPMethod.PUT>,
 <HTTPMethod.QUERY>,
 <HTTPMethod.TRACE>]
```

---
Source: Python documentation, https://docs.python.org/3/library/http.html. Licence: PSF License 2, examples 0BSD.
