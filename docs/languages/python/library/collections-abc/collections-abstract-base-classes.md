# collections.abc --- Abstract Base Classes for Containers: Collections Abstract Base Classes

The collections module offers the following `ABCs`,
where the "Abstract Methods" column lists all required abstract methods,
including those inherited from parent classes:

============================== ====================== ======================= ====================================================
ABC                            Inherits from          Abstract Methods        Mixin Methods
============================== ====================== ======================= ====================================================
`Container` [1]_                               `__contains__`
`Hashable` [1]_                                `__hash__`
`Iterable` [1]_ [2]_                           `__iter__`
`Iterator` [1]_         `Iterable`      `__next__`            `__iter__`
`Reversible` [1]_       `Iterable`      `__iter__`,
                                                      `__reversed__`
`Generator`  [1]_       `Iterator`      `send`, `throw`     `close`, `__iter__`, `__next__`
`Sized`  [1]_                                  `__len__`
`Callable`  [1]_                               `__call__`
`Collection`  [1]_      `Sized`,        `__contains__`,
                               `Iterable`,     `__iter__`,
                               `Container`     `__len__`

`Sequence`              `Reversible`,   `__getitem__`,        `__contains__`, `__iter__`, `__reversed__`,
                               `Collection`    `__len__`             `index`, and `count`

`MutableSequence`       `Sequence`      `__getitem__`,        Inherited `Sequence` methods and
                                                      `__setitem__`,        `append`, `clear`, `reverse`, `extend`,
                                                      `__delitem__`,        `pop`, `remove`, and `__iadd__`
                                                      `__len__`,
                                                      `insert`

`ByteString`            `Sequence`      `__getitem__`,        Inherited `Sequence` methods
                                                      `__len__`

`Set`                   `Collection`    `__contains__`,       `__le__`, `__lt__`, `__eq__`, `__ne__`,
                                                      `__iter__`,           `__gt__`, `__ge__`, `__and__`, `__or__`,
                                                      `__len__`             `__sub__`, `__rsub__`, `__xor__`, `__rxor__`
                                                                              and `isdisjoint`

`MutableSet`            `Set`           `__contains__`,       Inherited `Set` methods and
                                                      `__iter__`,           `clear`, `pop`, `remove`, `__ior__`,
                                                      `__len__`,            `__iand__`, `__ixor__`, and `__isub__`
                                                      `add`,
                                                      `discard`

`Mapping`               `Collection`    `__getitem__`,        `__contains__`, `keys`, `items`, `values`,
                                                      `__iter__`,           `get`, `__eq__`, and `__ne__`
                                                      `__len__`

`MutableMapping`        `Mapping`       `__getitem__`,        Inherited `Mapping` methods and
                                                      `__setitem__`,        `pop`, `popitem`, `clear`, `update`,
                                                      `__delitem__`,        and `setdefault`
                                                      `__iter__`,
                                                      `__len__`

`MappingView`           `Sized`                                 `__init__`, `__len__` and `__repr__`
`ItemsView`             `MappingView`,                          `__contains__`,
                               `Set`                                   `__iter__`
`KeysView`              `MappingView`,                          `__contains__`,
                               `Set`                                   `__iter__`
`ValuesView`            `MappingView`,                          `__contains__`, `__iter__`
                               `Collection`
`Awaitable` [1]_                               `__await__`
`Coroutine` [1]_        `Awaitable`     `__await__`,          `close`
                                                      `send`, `throw`
`AsyncIterable` [1]_                           `__aiter__`
`AsyncIterator` [1]_    `AsyncIterable` `__anext__`           `__aiter__`
`AsyncGenerator` [1]_   `AsyncIterator` `asend`, `athrow`   `aclose`, `__aiter__`, `__anext__`
`Buffer` [1]_                                  `__buffer__`
============================== ====================== ======================= ====================================================

---
Source: Python documentation, https://docs.python.org/3/library/collections.abc.html. Licence: PSF License 2, examples 0BSD.
