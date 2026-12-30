# unittest.mock --- getting started

New in version 3.3

    import asyncio
    import unittest
    from unittest.mock import Mock, MagicMock, AsyncMock, patch, call, sentinel

    class SomeClass:
        attribute = 'this is a doctest'

        @staticmethod
        def static_method():
            pass

---
Source: Python documentation, https://docs.python.org/3/library/unittest.mock-examples.html. Licence: PSF License 2, examples 0BSD.
