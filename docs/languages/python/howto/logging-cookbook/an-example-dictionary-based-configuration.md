# Logging cookbook: An example dictionary-based configuration

Below is an example of a logging configuration dictionary - it's taken from
the [documentation on the Django project](https://docs.djangoproject.com/en/stable/topics/logging/#configuring-logging).
This dictionary is passed to `config.dictConfig` to put the configuration into effect:

```python
LOGGING = {
    'version': 1,
    'disable_existing_loggers': False,
    'formatters': {
        'verbose': {
            'format': '{levelname} {asctime} {module} {process:d} {thread:d} {message}',
            'style': '{',
        },
        'simple': {
            'format': '{levelname} {message}',
            'style': '{',
        },
    },
    'filters': {
        'special': {
            '()': 'project.logging.SpecialFilter',
            'foo': 'bar',
        },
    },
    'handlers': {
        'console': {
            'level': 'INFO',
            'class': 'logging.StreamHandler',
            'formatter': 'simple',
        },
        'mail_admins': {
            'level': 'ERROR',
            'class': 'django.utils.log.AdminEmailHandler',
            'filters': ['special']
        }
    },
    'loggers': {
        'django': {
            'handlers': ['console'],
            'propagate': True,
        },
        'django.request': {
            'handlers': ['mail_admins'],
            'level': 'ERROR',
            'propagate': False,
        },
        'myproject.custom': {
            'handlers': ['console', 'mail_admins'],
            'level': 'INFO',
            'filters': ['special']
        }
    }
}
```

For more information about this configuration, you can see the [relevant
section](https://docs.djangoproject.com/en/stable/topics/logging/#configuring-logging)
of the Django documentation.

---
Source: Python documentation, https://docs.python.org/3/howto/logging-cookbook.html. Licence: PSF License 2, examples 0BSD.
