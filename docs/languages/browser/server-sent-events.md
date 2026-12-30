# Server-sent events

Traditionally, a web page has to send a request to the server to receive new data; that is, the page requests data from the server. With server-sent events, it's possible for a server to send new data to a web page at any time, by pushing messages to the web page. These incoming messages can be treated as _[Events](https://developer.mozilla.org/en-US/docs/Web/API/Event) + data_ inside the web page.

## Concepts and usage

To learn how to use server-sent events, see our article [Using server-sent events](https://developer.mozilla.org/en-US/docs/Web/API/Server-sent_events/Using_server-sent_events).

## Interfaces

- `EventSource`
  - : Defines all the features that handle connecting to a server, receiving events/data, errors, closing a connection, etc.

## Libraries

- [Mercure: a real-time communication protocol (publish-subscribe) built on top of SSE](https://mercure.rocks/)
- [Transmit: a native opinionated Server-Sent-Event (SSE) module built for AdonisJS](https://docs.adonisjs.com/guides/digging-deeper/server-sent-events)
- [EventSource polyfill for Node.js](https://github.com/EventSource/eventsource)
- intercooler.js [declarative SSE support](https://intercoolerjs.org/docs.html#sse)

## Examples

- [Simple SSE demo using PHP](https://github.com/mdn/dom-examples/tree/main/server-sent-events)

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/API/Server-sent_events. Licence: CC BY-SA 2.5, code examples CC0.
