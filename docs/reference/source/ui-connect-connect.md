# ui/internal/connect/connect.go: source of Fenvyr

[Documentation](../README.md) · Source files

Package connect links Fenvyr to online services the user has an account with, such as Claude, Figma and GitHub.  Nothing here runs by itself. A service is used only after the user connected it, only when they type its command, and it gets only what they typed and the files they named with an @. The engine has no part in it and stays offline.

## Functions

- [`init`](../source/ui-connect-connect-init.md) 
- [`Find`](../source/ui-connect-connect-find.md) Find returns the connector with this name, or nil.
- [`keysFile`](../source/ui-connect-connect-keysfile.md) 
- [`readKeys`](../source/ui-connect-connect-readkeys.md) 
- [`keys`](../source/ui-connect-connect-keys.md) keys returns what is saved for a service, or the key from its variable.
- [`saveKeys`](../source/ui-connect-connect-savekeys.md) 
- [`Wrap`](../source/ui-connect-connect-wrap.md) Wrap puts the connectors in front of an engine.
- [`Close`](../source/ui-connect-connect-close.md) Close ends the engine behind it.
- [`Cancel`](../source/ui-connect-connect-cancel.md) Cancel stops the running call, here or in the engine.
- [`states`](../source/ui-connect-connect-states.md) 
- [`text`](../source/ui-connect-connect-text.md) 
- [`Call`](../source/ui-connect-connect-call.md) Call has the shape of the engine&#x27;s own, so both interfaces can use either.
- [`do`](../source/ui-connect-connect-do.md) do runs one piece of work that Cancel can stop.
- [`Connect`](../source/ui-connect-connect-connect.md) Connect checks what the user filled in and keeps it on this computer.
- [`ask`](../source/ui-connect-connect-ask.md) 
- [`attach`](../source/ui-connect-connect-attach.md) attach adds the files that are named with an @ to the question.
- [`read`](../source/ui-connect-connect-read.md) read opens a text file of the project. OpenRoot refuses ways out of it.
- [`talk`](../source/ui-connect-connect-talk.md) talk returns what was said to a service before, without the oldest parts.
- [`remember`](../source/ui-connect-connect-remember.md) 
- [`fetch`](../source/ui-connect-connect-fetch.md) fetch sends one request and returns the open answer. Anything but a good answer becomes an error in plain words.
- [`unreachable`](../source/ui-connect-connect-unreachable.md) 
- [`reason`](../source/ui-connect-connect-reason.md) reason finds the explanation in an error, wherever a service puts it.
- [`refused`](../source/ui-connect-connect-refused.md) 
- [`getJSON`](../source/ui-connect-connect-getjson.md) 
- [`decode`](../source/ui-connect-connect-decode.md) 
- [`keep`](../source/ui-connect-connect-keep.md) keep downloads a picture or film into the gallery.

[ui/internal/connect/connect.go on GitHub](https://github.com/Zubair-hussain/FENVYR/blob/main/ui/internal/connect/connect.go)
