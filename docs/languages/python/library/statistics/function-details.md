# statistics --- Mathematical statistics functions: Function details

Note: The functions do not require the data given to them to be sorted.
However, for reading convenience, most of the examples show sorted sequences.

**`mean(data)`**

   Return the sample arithmetic mean of *data* which can be a sequence or iterable.

   The arithmetic mean is the sum of the data divided by the number of data
   points.  It is commonly called "the average", although it is only one of many
   different mathematical averages.  It is a measure of the central location of
   the data.

   If *data* is empty, `StatisticsError` will be raised.

   Some examples of use:

```python
>>> mean([1, 2, 3, 4, 4])
2.8
>>> mean([-1.0, 2.5, 3.25, 5.75])
2.625

>>> from fractions import Fraction as F
>>> mean([F(3, 7), F(1, 21), F(5, 3), F(1, 3)])
Fraction(13, 21)

>>> from decimal import Decimal as D
>>> mean([D("0.5"), D("0.75"), D("0.625"), D("0.375")])
Decimal('0.5625')
```

   **Note:**

      The mean is strongly affected by [outliers](https://en.wikipedia.org/wiki/Outlier) and is not necessarily a
      typical example of the data points. For a more robust, although less
      efficient, measure of [central tendency](https://en.wikipedia.org/wiki/Central_tendency), see `median`.

      The sample mean gives an unbiased estimate of the true population mean,
      so that when taken on average over all the possible samples,
      `mean(sample)` converges on the true mean of the entire population.  If
      *data* represents the entire population rather than a sample, then
      `mean(data)` is equivalent to calculating the true population mean μ.

**`fmean(data, weights=None)`**

   Convert *data* to floats and compute the arithmetic mean.

   This runs faster than the `mean` function and it always returns a
   `float`.  The *data* may be a sequence or iterable.  If the input
   dataset is empty, raises a `StatisticsError`.

```python
>>> fmean([3.5, 4.0, 5.25])
4.25
```

   Optional weighting is supported.  For example, a professor assigns a
   grade for a course by weighting quizzes at 20%, homework at 20%, a
   midterm exam at 30%, and a final exam at 30%:

```python
>>> grades = [85, 92, 83, 91]
>>> weights = [0.20, 0.20, 0.30, 0.30]
>>> fmean(grades, weights)
87.6
```

   If *weights* is supplied, it must be the same length as the *data* or
   a `ValueError` will be raised.

   New in version 3.8

   Changed in version 3.11
      Added support for *weights*.

**`geometric_mean(data)`**

   Convert *data* to floats and compute the geometric mean.

   The geometric mean indicates the central tendency or typical value of the
   *data* using the product of the values (as opposed to the arithmetic mean
   which uses their sum).

   Raises a `StatisticsError` if the input dataset is empty,
   if it contains a zero, or if it contains a negative value.
   The *data* may be a sequence or iterable.

   No special efforts are made to achieve exact results.
   (However, this may change in the future.)

```python
>>> round(geometric_mean([54, 24, 36]), 1)
36.0
```

   New in version 3.8

**`harmonic_mean(data, weights=None)`**

   Return the harmonic mean of *data*, a sequence or iterable of
   real-valued numbers.  If *weights* is omitted or `None`, then
   equal weighting is assumed.

   The harmonic mean is the reciprocal of the arithmetic `mean` of the
   reciprocals of the data. For example, the harmonic mean of three values *a*,
   *b* and *c* will be equivalent to `3/(1/a + 1/b + 1/c)`.  If one of the
   values is zero, the result will be zero.

   The harmonic mean is a type of average, a measure of the central
   location of the data.  It is often appropriate when averaging
   ratios or rates, for example speeds.

   Suppose a car travels 10 km at 40 km/hr, then another 10 km at 60 km/hr.
   What is the average speed?

```python
>>> harmonic_mean([40, 60])
48.0
```

   Suppose a car travels 40 km/hr for 5 km, and when traffic clears,
   speeds-up to 60 km/hr for the remaining 30 km of the journey. What
   is the average speed?

```python
>>> harmonic_mean([40, 60], weights=[5, 30])
56.0
```

   `StatisticsError` is raised if *data* is empty, any element
   is less than zero, or if the weighted sum isn't positive.

   The current algorithm has an early-out when it encounters a zero
   in the input.  This means that the subsequent inputs are not tested
   for validity.  (This behavior may change in the future.)

   New in version 3.6

   Changed in version 3.10
      Added support for *weights*.

**`kde(data, h, kernel='normal', *, cumulative=False)`**

   [Kernel Density Estimation (KDE)](https://www.itm-conferences.org/articles/itmconf/pdf/2018/08/itmconf_sam2018_00037.pdf):
   Create a continuous probability density function or cumulative
   distribution function from discrete samples.

   The basic idea is to smooth the data using [a kernel function](https://en.wikipedia.org/wiki/Kernel_(statistics)).
   to help draw inferences about a population from a sample.

   The degree of smoothing is controlled by the scaling parameter *h*
   which is called the bandwidth.  Smaller values emphasize local
   features while larger values give smoother results.

   The *kernel* determines the relative weights of the sample data
   points.  Generally, the choice of kernel shape does not matter
   as much as the more influential bandwidth smoothing parameter.

   Kernels that give some weight to every sample point include
   *normal* (*gauss*), *logistic*, and *sigmoid*.

   Kernels that only give weight to sample points within the bandwidth
   include *rectangular* (*uniform*), *triangular*, *parabolic*
   (*epanechnikov*), *quartic* (*biweight*), *triweight*, and *cosine*.

   If *cumulative* is true, will return a cumulative distribution function.

   A `StatisticsError` will be raised if the *data* sequence is empty.

   [Wikipedia has an example](https://en.wikipedia.org/wiki/Kernel_density_estimation#Example)
   where we can use `kde` to generate and plot a probability
   density function estimated from a small sample:

```python
>>> sample = [-2.1, -1.3, -0.4, 1.9, 5.1, 6.2]
>>> f_hat = kde(sample, h=1.5)
>>> xarr = [i/100 for i in range(-750, 1100)]
>>> yarr = [f_hat(x) for x in xarr]
```

   The points in `xarr` and `yarr` can be used to make a PDF plot:

   Because the returned `f_hat` function is typically called many times,
   it caches the *data* for performance. To support dynamic datasets, this
   cache automatically refreshes whenever the length of the *data* changes.
   This allows new samples to be added as they become available.

   New in version 3.13

**`kde_random(data, h, kernel='normal', *, seed=None)`**

   Return a function that makes a random selection from the estimated
   probability density function produced by `kde(data, h, kernel)`.

   Providing a *seed* allows reproducible selections. In the future, the
   values may change slightly as more accurate kernel inverse CDF estimates
   are implemented.  The seed may be an integer, float, str, or bytes.

   A `StatisticsError` will be raised if the *data* sequence is empty.

   Continuing the example for `kde`, we can use
   `kde_random` to generate new random selections from an
   estimated probability density function:

      >>> data = [-2.1, -1.3, -0.4, 1.9, 5.1, 6.2]
      >>> rand = kde_random(data, h=1.5, seed=8675309)
      >>> new_selections = [rand() for i in range(10)]
      >>> [round(x, 1) for x in new_selections]
      [0.7, 6.2, 1.2, 6.9, 7.0, 1.8, 2.5, -0.5, -1.8, 5.6]

   New in version 3.13

**`median(data)`**

   Return the median (middle value) of numeric data, using the common "mean of
   middle two" method.  If *data* is empty, `StatisticsError` is raised.
   *data* can be a sequence or iterable.

   The median is a robust measure of central location and is less affected by
   the presence of outliers.  When the number of data points is odd, the
   middle data point is returned:

```python
>>> median([1, 3, 5])
3
```

   When the number of data points is even, the median is interpolated by taking
   the average of the two middle values:

```python
>>> median([1, 3, 5, 7])
4.0
```

   This is suited for when your data is discrete, and you don't mind that the
   median may not be an actual data point.

   If the data is ordinal (supports order operations) but not numeric (doesn't
   support addition), consider using `median_low` or `median_high`
   instead.

**`median_low(data)`**

   Return the low median of numeric data.  If *data* is empty,
   `StatisticsError` is raised.  *data* can be a sequence or iterable.

   The low median is always a member of the data set.  When the number of data
   points is odd, the middle value is returned.  When it is even, the smaller of
   the two middle values is returned.

```python
>>> median_low([1, 3, 5])
3
>>> median_low([1, 3, 5, 7])
3
```

   Use the low median when your data are discrete and you prefer the median to
   be an actual data point rather than interpolated.

**`median_high(data)`**

   Return the high median of data.  If *data* is empty, `StatisticsError`
   is raised.  *data* can be a sequence or iterable.

   The high median is always a member of the data set.  When the number of data
   points is odd, the middle value is returned.  When it is even, the larger of
   the two middle values is returned.

```python
>>> median_high([1, 3, 5])
3
>>> median_high([1, 3, 5, 7])
5
```

   Use the high median when your data are discrete and you prefer the median to
   be an actual data point rather than interpolated.

**`median_grouped(data, interval=1.0)`**

   Estimates the median for numeric data that has been [grouped or binned](https://en.wikipedia.org/wiki/Data_binning) around the midpoints
   of consecutive, fixed-width intervals.

   The *data* can be any iterable of numeric data with each value being
   exactly the midpoint of a bin.  At least one value must be present.

   The *interval* is the width of each bin.

   For example, demographic information may have been summarized into
   consecutive ten-year age groups with each group being represented
   by the 5-year midpoints of the intervals:

```python
>>> from collections import Counter
>>> demographics = Counter({
...    25: 172,   # 20 to 30 years old
...    35: 484,   # 30 to 40 years old
...    45: 387,   # 40 to 50 years old
...    55:  22,   # 50 to 60 years old
...    65:   6,   # 60 to 70 years old
... })
...
```

   The 50th percentile (median) is the 536th person out of the 1071
   member cohort.  That person is in the 30 to 40 year old age group.

   The regular `median` function would assume that everyone in the
   tricenarian age group was exactly 35 years old.  A more tenable
   assumption is that the 484 members of that age group are evenly
   distributed between 30 and 40.  For that, we use
   `median_grouped`:

```python
>>> data = list(demographics.elements())
>>> median(data)
35
>>> round(median_grouped(data, interval=10), 1)
37.5
```

   The caller is responsible for making sure the data points are separated
   by exact multiples of *interval*.  This is essential for getting a
   correct result.  The function does not check this precondition.

   Inputs may be any numeric type that can be coerced to a float during
   the interpolation step.

**`mode(data)`**

   Return the single most common data point from discrete or nominal *data*.
   The mode (when it exists) is the most typical value and serves as a
   measure of central location.

   If there are multiple modes with the same frequency, returns the first one
   encountered in the *data*.  If the smallest or largest of those is
   desired instead, use `min(multimode(data))` or `max(multimode(data))`.
   If the input *data* is empty, `StatisticsError` is raised.

   `mode` assumes discrete data and returns a single value. This is the
   standard treatment of the mode as commonly taught in schools:

```python
>>> mode([1, 1, 2, 3, 3, 3, 3, 4])
3
```

   The mode is unique in that it is the only statistic in this package that
   also applies to nominal (non-numeric) data:

```python
>>> mode(["red", "blue", "blue", "red", "green", "red", "red"])
'red'
```

   Only hashable inputs are supported.  To handle type `set`,
   consider casting to `frozenset`.  To handle type `list`,
   consider casting to `tuple`.  For mixed or nested inputs, consider
   using this slower quadratic algorithm that only depends on equality tests:
   `max(data, key=data.count)`.

   Changed in version 3.8
      Now handles multimodal datasets by returning the first mode encountered.
      Formerly, it raised `StatisticsError` when more than one mode was
      found.

**`multimode(data)`**

   Return a list of the most frequently occurring values in the order they
   were first encountered in the *data*.  Will return more than one result if
   there are multiple modes or an empty list if the *data* is empty:

```python
>>> multimode('aabbbbccddddeeffffgg')
['b', 'd', 'f']
>>> multimode('')
[]
```

   New in version 3.8

**`pstdev(data, mu=None)`**

   Return the population standard deviation (the square root of the population
   variance).  See `pvariance` for arguments and other details.

```python
>>> pstdev([1.5, 2.5, 2.5, 2.75, 3.25, 4.75])
0.986893273527251
```

**`pvariance(data, mu=None)`**

   Return the population variance of *data*, a non-empty sequence or iterable
   of real-valued numbers.  Variance, or second moment about the mean, is a
   measure of the variability (spread or dispersion) of data.  A large
   variance indicates that the data is spread out; a small variance indicates
   it is clustered closely around the mean.

   If the optional second argument *mu* is given, it should be the *population*
   mean of the *data*.  It can also be used to compute the second moment around
   a point that is not the mean.  If it is missing or `None` (the default),
   the arithmetic mean is automatically calculated.

   Use this function to calculate the variance from the entire population.  To
   estimate the variance from a sample, the `variance` function is usually
   a better choice.

   Raises `StatisticsError` if *data* is empty.

   Examples:

```python
>>> data = [0.0, 0.25, 0.25, 1.25, 1.5, 1.75, 2.75, 3.25]
>>> pvariance(data)
1.25
```

   If you have already calculated the mean of your data, you can pass it as the
   optional second argument *mu* to avoid recalculation:

```python
>>> mu = mean(data)
>>> pvariance(data, mu)
1.25
```

   Decimals and Fractions are supported:

```python
>>> from decimal import Decimal as D
>>> pvariance([D("27.5"), D("30.25"), D("30.25"), D("34.5"), D("41.75")])
Decimal('24.815')

>>> from fractions import Fraction as F
>>> pvariance([F(1, 4), F(5, 4), F(1, 2)])
Fraction(13, 72)
```

   **Note:**

      When called with the entire population, this gives the population variance
      σ².  When called on a sample instead, this is the biased sample variance
      s², also known as variance with N degrees of freedom.

      If you somehow know the true population mean μ, you may use this
      function to calculate the variance of a sample, giving the known
      population mean as the second argument.  Provided the data points are a
      random sample of the population, the result will be an unbiased estimate
      of the population variance.

**`stdev(data, xbar=None)`**

   Return the sample standard deviation (the square root of the sample
   variance).  See `variance` for arguments and other details.

```python
>>> stdev([1.5, 2.5, 2.5, 2.75, 3.25, 4.75])
1.0810874155219827
```

**`variance(data, xbar=None)`**

   Return the sample variance of *data*, an iterable of at least two real-valued
   numbers.  Variance, or second moment about the mean, is a measure of the
   variability (spread or dispersion) of data.  A large variance indicates that
   the data is spread out; a small variance indicates it is clustered closely
   around the mean.

   If the optional second argument *xbar* is given, it should be the *sample*
   mean of *data*.  If it is missing or `None` (the default), the mean is
   automatically calculated.

   Use this function when your data is a sample from a population. To calculate
   the variance from the entire population, see `pvariance`.

   Raises `StatisticsError` if *data* has fewer than two values.

   Examples:

```python
>>> data = [2.75, 1.75, 1.25, 0.25, 0.5, 1.25, 3.5]
>>> variance(data)
1.3720238095238095
```

   If you have already calculated the sample mean of your data, you can pass it
   as the optional second argument *xbar* to avoid recalculation:

```python
>>> m = mean(data)
>>> variance(data, m)
1.3720238095238095
```

   This function does not attempt to verify that you have passed the actual mean
   as *xbar*.  Using arbitrary values for *xbar* can lead to invalid or
   impossible results.

   Decimal and Fraction values are supported:

```python
>>> from decimal import Decimal as D
>>> variance([D("27.5"), D("30.25"), D("30.25"), D("34.5"), D("41.75")])
Decimal('31.01875')

>>> from fractions import Fraction as F
>>> variance([F(1, 6), F(1, 2), F(5, 3)])
Fraction(67, 108)
```

   **Note:**

      This is the sample variance s² with Bessel's correction, also known as
      variance with N-1 degrees of freedom.  Provided that the data points are
      representative (e.g. independent and identically distributed), the result
      should be an unbiased estimate of the true population variance.

      If you somehow know the actual population mean μ you should pass it to the
      `pvariance` function as the *mu* parameter to get the variance of a
      sample.

**`quantiles(data, *, n=4, method='exclusive')`**

   Divide *data* into *n* continuous intervals with equal probability.
   Returns a list of `n - 1` cut points separating the intervals.

   Set *n* to 4 for quartiles (the default).  Set *n* to 10 for deciles.  Set
   *n* to 100 for percentiles which gives the 99 cuts points that separate
   *data* into 100 equal sized groups.  Raises `StatisticsError` if *n*
   is not least 1.

   The *data* can be any iterable containing sample data.  For meaningful
   results, the number of data points in *data* should be larger than *n*.
   Raises `StatisticsError` if there is not at least one data point.

   The cut points are linearly interpolated from the
   two nearest data points.  For example, if a cut point falls one-third
   of the distance between two sample values, `100` and `112`, the
   cut-point will evaluate to `104`.

   The *method* for computing quantiles can be varied depending on
   whether the *data* includes or excludes the lowest and
   highest possible values from the population.

   The default *method* is "exclusive" and is used for data sampled from
   a population that can have more extreme values than found in the
   samples.  The portion of the population falling below the *i-th* of
   *m* sorted data points is computed as `i / (m + 1)`.  Given nine
   sample values, the method sorts them and assigns the following
   percentiles: 10%, 20%, 30%, 40%, 50%, 60%, 70%, 80%, 90%.

   Setting the *method* to "inclusive" is used for describing population
   data or for samples that are known to include the most extreme values
   from the population.  The minimum value in *data* is treated as the 0th
   percentile and the maximum value is treated as the 100th percentile.
   The portion of the population falling below the *i-th* of *m* sorted
   data points is computed as `(i - 1) / (m - 1)`.  Given 11 sample
   values, the method sorts them and assigns the following percentiles:
   0%, 10%, 20%, 30%, 40%, 50%, 60%, 70%, 80%, 90%, 100%.

```python
# Decile cut points for empirically sampled data
>>> data = [105, 129, 87, 86, 111, 111, 89, 81, 108, 92, 110,
...         100, 75, 105, 103, 109, 76, 119, 99, 91, 103, 129,
...         106, 101, 84, 111, 74, 87, 86, 103, 103, 106, 86,
...         111, 75, 87, 102, 121, 111, 88, 89, 101, 106, 95,
...         103, 107, 101, 81, 109, 104]
>>> [round(q, 1) for q in quantiles(data, n=10)]
[81.0, 86.2, 89.0, 99.4, 102.5, 103.6, 106.0, 109.8, 111.0]
```

   New in version 3.8

   Changed in version 3.13
      No longer raises an exception for an input with only a single data point.
      This allows quantile estimates to be built up one sample point
      at a time becoming gradually more refined with each new data point.

**`covariance(x, y, /)`**

   Return the sample covariance of two sequence inputs *x* and *y*. Covariance
   is a measure of the joint variability of two inputs.

   Both inputs must be of the same length (no less than two), otherwise
   `StatisticsError` is raised.

   Examples:

```python
>>> x = [1, 2, 3, 4, 5, 6, 7, 8, 9]
>>> y = [1, 2, 3, 1, 2, 3, 1, 2, 3]
>>> covariance(x, y)
0.75
>>> z = [9, 8, 7, 6, 5, 4, 3, 2, 1]
>>> covariance(x, z)
-7.5
>>> covariance(z, x)
-7.5
```

   New in version 3.10

**`correlation(x, y, /, *, method='linear')`**

   Return the [Pearson's correlation coefficient](https://en.wikipedia.org/wiki/Pearson_correlation_coefficient)
   for two sequence inputs. Pearson's correlation coefficient *r* takes values
   between -1 and +1. It measures the strength and direction of a linear
   relationship.

   If *method* is "ranked", computes [Spearman's rank correlation coefficient](https://en.wikipedia.org/wiki/Spearman%27s_rank_correlation_coefficient)
   for two inputs. The data is replaced by ranks.  Ties are averaged so that
   equal values receive the same rank.  The resulting coefficient measures the
   strength of a monotonic relationship.

   Spearman's correlation coefficient is appropriate for ordinal data or for
   continuous data that doesn't meet the linear proportion requirement for
   Pearson's correlation coefficient.

   Both inputs must be of the same length (no less than two), and need
   not to be constant, otherwise `StatisticsError` is raised.

   Example with [Kepler's laws of planetary motion](https://en.wikipedia.org/wiki/Kepler's_laws_of_planetary_motion):

```python
>>> # Mercury, Venus, Earth, Mars, Jupiter, Saturn, Uranus, and  Neptune
>>> orbital_period = [88, 225, 365, 687, 4331, 10_756, 30_687, 60_190]    # days
>>> dist_from_sun = [58, 108, 150, 228, 778, 1_400, 2_900, 4_500] # million km

>>> # Show that a perfect monotonic relationship exists
>>> correlation(orbital_period, dist_from_sun, method='ranked')
1.0

>>> # Observe that a linear relationship is imperfect
>>> round(correlation(orbital_period, dist_from_sun), 4)
0.9882

>>> # Demonstrate Kepler's third law: There is a linear correlation
>>> # between the square of the orbital period and the cube of the
>>> # distance from the sun.
>>> period_squared = [p * p for p in orbital_period]
>>> dist_cubed = [d * d * d for d in dist_from_sun]
>>> round(correlation(period_squared, dist_cubed), 4)
1.0
```

   New in version 3.10

   Changed in version 3.12
      Added support for Spearman's rank correlation coefficient.

**`linear_regression(x, y, /, *, proportional=False)`**

   Return the slope and intercept of [simple linear regression](https://en.wikipedia.org/wiki/Simple_linear_regression)
   parameters estimated using ordinary least squares. Simple linear
   regression describes the relationship between an independent variable *x* and
   a dependent variable *y* in terms of this linear function:

      *y = slope \* x + intercept + noise*

   where `slope` and `intercept` are the regression parameters that are
   estimated, and `noise` represents the
   variability of the data that was not explained by the linear regression
   (it is equal to the difference between predicted and actual values
   of the dependent variable).

   Both inputs must be sequences of the same length (no less than two), and
   the independent variable *x* cannot be constant;
   otherwise a `StatisticsError` is raised.

   For example, we can use the [release dates of the Monty
   Python films](https://en.wikipedia.org/wiki/Monty_Python#Films)
   to predict the cumulative number of Monty Python films
   that would have been produced by 2019
   assuming that they had kept the pace.

```python
>>> year = [1971, 1975, 1979, 1982, 1983]
>>> films_total = [1, 2, 3, 4, 5]
>>> slope, intercept = linear_regression(year, films_total)
>>> round(slope * 2019 + intercept)
16
```

   If *proportional* is true, the independent variable *x* and the
   dependent variable *y* are assumed to be directly proportional.
   The data is fit to a line passing through the origin.
   Since the *intercept* will always be 0.0, the underlying linear
   function simplifies to:

      *y = slope \* x + noise*

   Continuing the example from `correlation`, we look to see
   how well a model based on major planets can predict the orbital
   distances for dwarf planets:

```python
>>> model = linear_regression(period_squared, dist_cubed, proportional=True)
>>> slope = model.slope

>>> # Dwarf planets:   Pluto,  Eris,    Makemake, Haumea, Ceres
>>> orbital_periods = [90_560, 204_199, 111_845, 103_410, 1_680]  # days
>>> predicted_dist = [math.cbrt(slope * (p * p)) for p in orbital_periods]
>>> list(map(round, predicted_dist))
[5912, 10166, 6806, 6459, 414]

>>> [5_906, 10_152, 6_796, 6_450, 414]  # actual distance in million km
[5906, 10152, 6796, 6450, 414]
```

   New in version 3.10

   Changed in version 3.11
      Added support for *proportional*.

---
Source: Python documentation, https://docs.python.org/3/library/statistics.html. Licence: PSF License 2, examples 0BSD.
