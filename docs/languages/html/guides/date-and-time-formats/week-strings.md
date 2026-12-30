# Using date and time formats in HTML: Week strings

A week string specifies a week within a particular year. A **valid week string** consists of a valid [year number](#year_numbers), followed by a hyphen character (`-`, or U+002D), then the capital letter `W` (U+0057), followed by a two-digit week of the year value.

The week of the year is a two-digit string between `01` and `53`. Each week begins on Monday and ends on Sunday. That means it's possible for the first few days of January to be considered part of the previous week-year, and for the last few days of December to be considered part of the following week-year. The first week of the year is the week that contains the _first Thursday of the year_. For example, the first Thursday of 1953 was on January 1, so that week—beginning on Monday, December 29—is considered the first week of the year. Therefore, December 30, 1952 occurs during the week `1953-W01`.

A year has 53 weeks if:

- The first day of the calendar year (January 1) is a Thursday **or**
- The first day of the year (January 1) is a Wednesday and the year is a [leap year](#leap_years)

All other years have 52 weeks.

| Week string | Week and year (Date range)                        |
| ----------- | ------------------------------------------------- |
| `2001-W37`  | Week 37, 2001 (September 10-16, 2001)             |
| `1953-W01`  | Week 1, 1953 (December 29, 1952-January 4, 1953)  |
| `1948-W53`  | Week 53, 1948 (December 27, 1948-January 2, 1949) |
| `1949-W01`  | Week 1, 1949 (January 3-9, 1949)                  |
| `0531-W16`  | Week 16, 531 (April 13-19, 531)                   |
| `0042-W04`  | Week 4, 42 (January 21-27, 42)                    |

Note that both the year and week numbers are padded with leading zeroes, with the year padded to four digits and the week to two.

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/HTML/Guides/Date_and_time_formats. Licence: CC BY-SA 2.5, code examples CC0.
