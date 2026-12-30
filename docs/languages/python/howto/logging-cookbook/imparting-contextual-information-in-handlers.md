# Logging cookbook: Imparting contextual information in handlers

Each `Handler` has its own chain of filters.
If you want to add contextual information to a `LogRecord` without leaking
it to other handlers, you can use a filter that returns
a new `LogRecord` instead of modifying it in-place, as shown in the following script:

```python
import copy
import logging

def filter(record: logging.LogRecord):
    record = copy.copy(record)
    record.user = 'jim'
    return record

if __name__ == '__main__':
    logger = logging.getLogger()
    logger.setLevel(logging.INFO)
    handler = logging.StreamHandler()
    formatter = logging.Formatter('%(message)s from %(user)-8s')
    handler.setFormatter(formatter)
    handler.addFilter(filter)
    logger.addHandler(handler)

    logger.info('A log message')
```

---
Source: Python documentation, https://docs.python.org/3/howto/logging-cookbook.html. Licence: PSF License 2, examples 0BSD.
