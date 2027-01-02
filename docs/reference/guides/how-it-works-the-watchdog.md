# The watchdog

[Documentation](../README.md) · How it works

`engine/src/watchdog` keeps Fenvyr from overloading the computer, and your text from leaving it. It is a set of fixed rules, not a language model: a model would need the processor and the graphics card it has to protect. It is always on.

Each file in `circuits/` judges one thing:

<table><tr><th>Circuit</th><th>What it does</th></tr><tr><td>Processor</td><td>Keeps Fenvyr and the programs it starts below 80% of the whole processor, and lower when other programs are busy</td></tr><tr><td>Graphics card</td><td>Gives models short breaks, so that the card stays near 80% on average. Peaks of a few seconds can be higher</td></tr><tr><td>Heat</td><td>Slower from 80 °C, and the work ends at 90 °C. New work waits until the computer is cool</td></tr><tr><td>Memory</td><td>Ends the work before the memory is full, at 4%</td></tr><tr><td>Disk</td><td>No new pictures or videos with less than 1 GB free</td></tr><tr><td>Battery</td><td>Without the charger nothing goes above 50%, and no drawing starts below 20%</td></tr><tr><td>Network</td><td>Looks at the connections of the language and picture models about once a second, and ends one that contacts another computer</td></tr><tr><td>Secrets</td><td>Hides passwords and keys in your environment from compilers, plugins and models. A command of your own, as in <code>/fix run npm test</code>, still gets them</td></tr></table>

`/watchdog`, or Watchdog in the sidebar of the app window, shows what each circuit measures. `/watchdog cpu 60`, `gpu 60` and `heat 75` change a limit: 20 to 90 percent, and 60 to 85 °C. The limits are in `~/.fenvyr/watchdog.json`, where `keep_env` can list names that should not be hidden, such as the token of a private package registry.

`~/.fenvyr/logs/watchdog.log` says what was done, in numbers only. It never holds your questions, code or file names, stays below about 1 MB and is not sent anywhere.

What it cannot do: it does not control other programs. Windows tells the temperature of the processor only to administrators, so there only the graphics card's is known. The load of a graphics card is read from NVIDIA cards everywhere, from AMD cards on Linux, and on a Mac. Elsewhere models get breaks of a fixed length. A connection of a few milliseconds can be missed.

[Source of this page: docs/HOW_IT_WORKS.md](https://github.com/Zubair-hussain/FENVYR/blob/main/docs/HOW_IT_WORKS.md)
