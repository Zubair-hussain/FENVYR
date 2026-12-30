# Logger: logger.levels

* {Object}

Immutable descriptors for the built-in levels:

| Name    | Value |
| ------- | ----: |
| `trace` |    10 |
| `debug` |    20 |
| `info`  |    30 |
| `warn`  |    40 |
| `error` |    50 |
| `fatal` |    60 |

[`'defaultLoggerProviderChanged'`]: #event-defaultloggerproviderchanged
[`--experimental-logger`]: cli.md#--experimental-logger
[`@nodejs/logger`]: https://github.com/nodejs/logger
[`AggregateProvider`]: #class-aggregateprovider
[`ConsoleProvider`]: #class-consoleprovider
[`EventProvider`]: #class-eventprovider
[`JSON.stringify()`]: https://developer.mozilla.org/en-US/docs/Web/JavaScript/Reference/Global_Objects/JSON/stringify
[`TracingChannel`]: diagnostics_channel.md#class-tracingchannel
[`channel.bindStore()`]: diagnostics_channel.md#channelbindstorestore-transform
[`consoleProvider.flush()`]: #consoleproviderflushcallback
[`consoleProvider.flushSync()`]: #consoleproviderflushsync
[`consoleProvider.stream`]: #consoleproviderstream
[`fs.Utf8Stream`]: fs.md#class-fsutf8stream
[`logger.create()`]: #loggercreateprovider-options
[`logger.getDefaultProvider()`]: #loggergetdefaultprovider
[`logger.setDefaultProvider()`]: #loggersetdefaultproviderprovider
[`util.inspect()`]: util.md#utilinspectobject-options
[`worker.terminate()`]: worker_threads.md#workerterminate
[log event]: #log-events

---
Source: Node.js documentation, https://nodejs.org/api/logger.html. Licence: MIT.
