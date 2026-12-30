# xmlrpc.server --- Basic XML-RPC servers: Documenting XMLRPC server

These classes extend the above classes to serve HTML documentation in response
to HTTP GET requests.  Servers can either be free standing, using
`DocXMLRPCServer`, or embedded in a CGI environment, using
`DocCGIXMLRPCRequestHandler`.

**`DocXMLRPCServer(addr, requestHandler=DocXMLRPCRequestHandler,\`**

               logRequests=True, allow_none=False, encoding=None,\
               bind_and_activate=True, use_builtin_types=True)

   Create a new server instance. All parameters have the same meaning as for
   `SimpleXMLRPCServer`; *requestHandler* defaults to
   `DocXMLRPCRequestHandler`.

   Changed in version 3.3
      The *use_builtin_types* flag was added.

**`DocCGIXMLRPCRequestHandler()`**

   Create a new instance to handle XML-RPC requests in a CGI environment.

**`DocXMLRPCRequestHandler()`**

   Create a new request handler instance. This request handler supports XML-RPC
   POST requests, documentation GET requests, and modifies logging so that the
   *logRequests* parameter to the `DocXMLRPCServer` constructor parameter is
   honored.

---
Source: Python documentation, https://docs.python.org/3/library/xmlrpc.server.html. Licence: PSF License 2, examples 0BSD.
