# Start here

Every DSP result has a boundary convention, whether or not the code makes it obvious. What was sampled? What is outside the recorded block? What does zero mean? Answer those questions before comparing algorithms.

## Pick a route through the book

- [1–7](chapters/01.md): first establish signal representation, conversions, system properties and convolution.
- [8–14](chapters/08.md): relate time-domain records to spectra, computational algorithms and other transform bases.
- [15–21](chapters/15.md): choose a filter by its intended behavior, startup and resource budget.
- [22–30](chapters/22.md): use those ideas in audio, imaging, compression and computing applications.
- [31–34](chapters/31.md): go deeper on complex signals and analytic transforms.

## Moving average startup lab

![Width-three trailing average for samples 6, −3, 0, 9; first two output policies differ at record startup](images/startup-windows.svg)

Run the [Python model](examples/python/moving_average.py) or [Rust model](examples/rust/moving_average.rs) and read the [independent tests](tests/test_moving_average.py). For input `[6, −3, 0, 9]` and width three:

| Startup policy | Output as exact sum/divisor | Why pick it? |
| --- | --- | --- |
| Zero-filled history | 6/3, 3/3, 3/3, 6/3 | The stream truly starts from zero, or the implementation’s reset defines that history. |
| Partial window | 6/1, 3/2, 3/3, 6/3 | Report available data immediately without assuming missing samples are zero. It is not the same fixed LTI filter during startup. |
| Valid window only | 3/3, 6/3 | You need a full, comparable sample window and can wait before the first result. |

The running total subtracts the outgoing sample and adds the incoming one, so updates are constant work per input once the window is allocated. The width-four boxcar has zero steady-state gain at ¼ cycle/sample, but nearby frequencies are not all removed. That observation does not characterize the startup transient. [Chapter 15](chapters/15.md) develops the moving-average filter and its practical limits.

**Try it:** Reset with a constant input of 5. Under which policies does the first available output equal 5? What does your application prefer: a simulated prior history or a delayed first output?
