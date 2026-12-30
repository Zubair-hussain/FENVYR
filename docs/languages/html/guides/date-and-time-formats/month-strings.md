# Using date and time formats in HTML: Month strings

A month string represents a specific month in time, rather than a generic month of the year. That is, rather than representing "January," an HTML month string represents a month and year paired, like "January 1972."

A **valid month string** consists of a valid [year number](#year_numbers) (a string of at least four digits), followed by a hyphen character (`-`, or U+002D), followed by a two-digit numeric [month number](#months_of_the_year), where `01` represents January and `12` represents December.

| Month string | Month and year   |
| ------------ | ---------------- |
| `17310-09`   | September, 17310 |
| `2019-01`    | January, 2019    |
| `1993-11`    | November, 1993   |
| `0571-04`    | April, 571       |
| `0001-07`    | July, 1 C.E.     |

Notice that all years are at least four characters long; years that are fewer than four digits long are padded with leading zeroes.

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/HTML/Guides/Date_and_time_formats. Licence: CC BY-SA 2.5, code examples CC0.
