# Agent communication and coordination

**Agents** is the JavaScript formal terminology for describing autonomous JavaScript executors. Most JavaScript you write gets executed in a single thread, but you may create more threads with specific platform APIs such as [web workers](https://developer.mozilla.org/en-US/docs/Web/API/Web_Workers_API).

This guide explains general computer science concepts related to thread coordination and how JavaScript implements them. It also introduces the APIs for enabling cross-thread communication: `postMessage()`, `SharedArrayBuffer`, and `Atomics`.

It is recommended to understand [Typed arrays](https://developer.mozilla.org/en-US/docs/Web/JavaScript/Guide/Typed_arrays) before reading this. Afterwards, you can continue with the [Execution model](https://developer.mozilla.org/en-US/docs/Web/JavaScript/Reference/Execution_model) reference to dive into the technical details.

> [!NOTE]
> In this article, we will use "thread" and "agent" interchangeably. An agent is a JavaScript engine abstraction, while a thread is an implementation detail; an agent may or may not run in a separate operating system thread. Technically, we should have used "agents" everywhere because you can only interact with agents in JavaScript, but when talking about general computer science concepts like locks, it's much more natural to use "threads".
>
> Also, this guide has nothing to do with [AI agents](https://en.wikipedia.org/wiki/AI_agent).

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/JavaScript/Guide/Agent_communication_and_coordination. Licence: CC BY-SA 2.5, code examples CC0.
