# Logger: Class: AggregateProvider

The `AggregateProvider` delivers log events to a fixed list of providers. It
enables an event when at least one provider enables it. Each provider's
`isEnabled()` method is checked again immediately before delivery, and a
provider that returns `false` does not receive the event. Providers are called
in list order. Exceptions propagate immediately and prevent later providers
from being called.

### `new AggregateProvider(providers)`

* `providers` {Object\[]} The providers that receive log events.

The array may be empty. The providers are copied and validated during
construction. Duplicate and nested aggregate providers are supported.

### `aggregateProvider.providers`

* {Object\[]}

The frozen provider list. The provider objects themselves are not frozen.

---
Source: Node.js documentation, https://nodejs.org/api/logger.html. Licence: MIT.
