# 0013: Brimful may take 15% of a core on average

2026-12-20

## What happened

Every plugin's suite holds one instance under a tenth of a core on
average, at every rate and buffer, and no block over half its own
length (`is_within_budget`). Brimful is a whole mastering chain: at
its lightest depth it measures 6% to 8% of a core on a quiet
machine. On the machines the check runs on, which are shared, single
rows of the same check have read from 5.8% to 12.3% within one run.

So the check failed for Brimful on days when nothing in Brimful had
changed: on 9 December (`docs/performance.md`), on four of the full
checks run on 19 December for changes to the setup and the editor,
and in CI on Windows on 20 December, where one row read 11.45% and
the other eleven 6.3% to 7.9%. Each time it passed when run again.
A check that fails for no change stops being read.

## Decided

The owner's word, 20 December 2026: raise the limit for Brimful.

- A plugin's suite may say a mean ceiling of its own:
  `kit_test::suite!(Plugin, mean: 0.15)`. It is said in the plugin's
  own `tests/suite.rs`, beside why, and nowhere else.
- Brimful's is 15%. That is twice what it measures on a quiet
  machine and above every reading that failed it.
- The other ceiling does not move for anyone: no block may take over
  half its own length.
- Every other plugin stays at a tenth of a core. A plugin is not
  given more room to get it past a bad day: the owner gives it, for
  a plugin whose honest cost leaves the noise no room, and it is
  written down here.

## What this gives up

Brimful could now grow by half again before its own check says so.
What it costs is measured and written in `docs/performance.md` when
it changes, which is where a real rise would be seen.

## Not done here

Hindsight and Second Wind have reached the line on the same noise
(`docs/performance.md`). They are not given more room by this. How
the budget is measured on a shared machine, the best of several
passes or a quieter place to run it, is still open.

## Since: Kit Limiter, and measured again

2026-12-26, the owner's word on both.

- Kit Limiter's is 15% as well. It is Brimful's bands and ceiling taken out as a plugin of its own, it measures 4% to 8%, and in CI on Windows on 27 December three rows one after the other read 10.2% to 11.7% while the other nine read 6.0% to 7.8%. The two are given the same room for the same reason.
- What is over its ceiling, for any plugin, is measured again once the rest have been, twice at most, and fails only if it is over every time. The ceilings are the same. Other work on the machine only adds to what is measured, so a plugin that costs too much is over each time and one that was unlucky is not. That is the answer to the question left open above.
