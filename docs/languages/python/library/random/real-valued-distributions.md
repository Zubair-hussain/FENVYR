# random --- Generate pseudo-random numbers: Real-valued distributions

The following functions generate specific real-valued distributions. Function
parameters are named after the corresponding variables in the distribution's
equation, as used in common mathematical practice; most of these equations can
be found in any statistics text.

**`random()`**

   Return the next random floating-point number in the range `0.0 <= X < 1.0`

   The boolean expression `random() < p` is `True` with probability
   `p`.

**`uniform(a, b)`**

   Return a random floating-point number *N* such that `a <= N <= b` for
   `a <= b` and `b <= N <= a` for `b < a`.

   The end-point value `b` may or may not be included in the range
   depending on floating-point rounding in the expression
   `a + (b-a) * random()`.

**`triangular(low, high, mode)`**

   Return a random floating-point number *N* such that `low <= N <= high` and
   with the specified *mode* between those bounds.  The *low* and *high* bounds
   default to zero and one.  The *mode* argument defaults to the midpoint
   between the bounds, giving a symmetric distribution.

**`betavariate(alpha, beta)`**

   Beta distribution.  Conditions on the parameters are `alpha > 0` and
   `beta > 0`. Returned values range between 0 and 1.

**`expovariate(lambd = 1.0)`**

   Exponential distribution.  *lambd* is 1.0 divided by the desired
   mean.  It should be nonzero.  (The parameter would be called
   "lambda", but that is a reserved word in Python.)  Returned values
   range from 0 to positive infinity if *lambd* is positive, and from
   negative infinity to 0 if *lambd* is negative.

   Changed in version 3.12
      Added the default value for `lambd`.

**`gammavariate(alpha, beta)`**

   Gamma distribution.  (*Not* the gamma function!)  The shape and
   scale parameters, *alpha* and *beta*, must have positive values.
   (Calling conventions vary and some sources define 'beta'
   as the inverse of the scale).

   The probability distribution function is:

```python
          x ** (alpha - 1) * math.exp(-x / beta)
pdf(x) =  --------------------------------------
            math.gamma(alpha) * beta ** alpha
```

**`gauss(mu=0.0, sigma=1.0)`**

   Normal distribution, also called the Gaussian distribution.
   *mu* is the mean,
   and *sigma* is the standard deviation.  This is slightly faster than
   the `normalvariate` function defined below.

   Multithreading note:  When two threads call this function
   simultaneously, it is possible that they will receive the
   same return value.  This can be avoided in three ways.
   1) Have each thread use a different instance of the random
   number generator. 2) Put locks around all calls. 3) Use the
   slower, but thread-safe `normalvariate` function instead.

   Changed in version 3.11
      *mu* and *sigma* now have default arguments.

**`lognormvariate(mu, sigma)`**

   Log normal distribution.  If you take the natural logarithm of this
   distribution, you'll get a normal distribution with mean *mu* and standard
   deviation *sigma*.  *mu* can have any value, and *sigma* must be greater than
   zero.

**`normalvariate(mu=0.0, sigma=1.0)`**

   Normal distribution.  *mu* is the mean, and *sigma* is the standard deviation.

   Changed in version 3.11
      *mu* and *sigma* now have default arguments.

**`vonmisesvariate(mu, kappa)`**

   *mu* is the mean angle, expressed in radians between 0 and 2\*\ *pi*, and *kappa*
   is the concentration parameter, which must be greater than or equal to zero.  If
   *kappa* is equal to zero, this distribution reduces to a uniform random angle
   over the range 0 to 2\*\ *pi*.

**`paretovariate(alpha)`**

   Pareto distribution.  *alpha* is the shape parameter.

**`weibullvariate(alpha, beta)`**

   Weibull distribution.  *alpha* is the scale parameter and *beta* is the shape
   parameter.

---
Source: Python documentation, https://docs.python.org/3/library/random.html. Licence: PSF License 2, examples 0BSD.
