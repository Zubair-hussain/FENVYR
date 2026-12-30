# Document: cookie property: Notes

- Starting with Firefox 2, a better mechanism for client-side storage is available - [WHATWG DOM Storage](https://developer.mozilla.org/en-US/docs/Web/API/Web_Storage_API).
- You can delete a cookie by updating its expiration time to zero.
- Keep in mind that the more cookies you have, the more data will be transferred between the server and the client for each request.
  This will make each request slower.
  It is highly recommended for you to use [WHATWG DOM Storage](https://developer.mozilla.org/en-US/docs/Web/API/Web_Storage_API) if you are going to keep "client-only" data.
- [RFC 2965](https://datatracker.ietf.org/doc/html/rfc2965) (Section 5.3, "Implementation Limits") specifies that there should be **no maximum length** of a cookie's key or value size, and encourages implementations to support **arbitrarily large cookies**.
  Each browser's implementation maximum will necessarily be different, so consult individual browser documentation.

The reason for the asymmetry between getting and setting the `document.cookie` accessor property is due to the client-server nature of cookies, which differs from other client-client storage methods (like, for instance, [localStorage](https://developer.mozilla.org/en-US/docs/Web/API/Web_Storage_API)):

- The server tells the client to store a cookie:

  ```http
  HTTP/1.0 200 OK
  Content-type: text/html
  Set-Cookie: cookie_name1=cookie_value1
  Set-Cookie: cookie_name2=cookie_value2; expires=Sun, 16 Jul 3567 06:23:41 GMT

  [content of the page here]
  ```

- The client sends back to the server its cookies previously stored:

  ```http
  GET /sample_page.html HTTP/1.1
  Host: www.example.org
  Cookie: cookie_name1=cookie_value1; cookie_name2=cookie_value2
  Accept: */*
  ```

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/API/Document/cookie. Licence: CC BY-SA 2.5, code examples CC0.
