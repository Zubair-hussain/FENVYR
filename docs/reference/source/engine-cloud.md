# engine/src/cloud.rs: source of Fenvyr

[Documentation](../README.md) · Source files

Stronger coding models on Fenvyr&#x27;s own service, for people with a paid key. See cloud/.  Nothing is sent before you connect with a key, and then only the questions for which a cloud model answers. Passwords and keys found in the text are replaced first, and put back into the answer on this computer.  curl makes the connection: Windows, macOS and nearly every Linux have it, and it checks the server&#x27;s certificate with the system&#x27;s own list.

## Functions

- [`file`](../source/engine-cloud-file.md) 
- [`account`](../source/engine-cloud-account.md) 
- [`models`](../source/engine-cloud-models.md) The cloud models that can be used now: none without a key.
- [`command`](../source/engine-cloud-command.md) `cloud`, `cloud connect ADDRESS KEY` and `cloud off`.
- [`new`](../source/engine-cloud-new.md) 
- [`save`](../source/engine-cloud-save.md) 
- [`show`](../source/engine-cloud-show.md) 
- [`about`](../source/engine-cloud-about.md) How long the key works, and how much of this month is used.
- [`reach`](../source/engine-cloud-reach.md) The service has several addresses, and some networks block one of them. curl stays with the first, so the others are…
- [`ways`](../source/engine-cloud-ways.md) One line for curl for every address of the service.
- [`request`](../source/engine-cloud-request.md) What curl reads from its input. Arguments would be visible to other programs.
- [`chat`](../source/engine-cloud-chat.md) 
- [`answer`](../source/engine-cloud-answer.md) 
- [`status`](../source/engine-cloud-status.md) curl ends with the status and the time it took to get a safe connection. Without one, nothing was sent.
- [`failed`](../source/engine-cloud-failed.md) 
- [`curl`](../source/engine-cloud-curl.md) Sends one request. The answer comes line by line, and its last line is the status.
- [`refused`](../source/engine-cloud-refused.md) 
- [`cover`](../source/engine-cloud-cover.md) 
- [`uncover`](../source/engine-cloud-uncover.md) 
- [`key`](../source/engine-cloud-key.md) 
- [`server`](../source/engine-cloud-server.md) A server on this computer that gives each answer once, and returns what it was asked.
- [`reply`](../source/engine-cloud-reply.md) 
- [`ask`](../source/engine-cloud-ask.md) 

[engine/src/cloud.rs on GitHub](https://github.com/Zubair-hussain/FENVYR/blob/main/engine/src/cloud.rs)
