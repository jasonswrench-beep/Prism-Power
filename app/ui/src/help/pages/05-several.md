# Several tests, and dropout

These boxes are folded away at the bottom of the form.

## Several tests

Each test at an alpha of .05 has a 5% chance of a false alarm when there is no real effect. With several tests, the chance that at least one is a false alarm grows. Sharing alpha among them keeps that overall chance where you want it.

- **Bonferroni** divides alpha by the number of tests. It is simple and always safe.
- **Šidák** gives each test slightly more. It is exact when the tests are independent of each other.
- **Holm’s method** is better than Bonferroni when you analyze the data. Its strictest step is the same as Bonferroni’s, so plan with Bonferroni.

Count the tests that answer the same question. Tests of separate questions usually don’t need to share alpha.

## Dropout

Enter the share of people who may leave or have unusable data, such as .15. The answer then gives two numbers: how many you need at the end, and how many to **recruit** so that enough remain. Earlier studies like yours are the best guide.

If the people who leave differ from the people who stay, recruiting more doesn’t repair the results. It only keeps the sample large enough.
