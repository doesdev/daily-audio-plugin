# 0009: A plugin may be as loud as its levels ask

2026-12-18

`output_is_finite` held every plugin, at any settings, to a peak
under 16: 24 dB over full scale, "not one that would blow a speaker".
Every effect since the one knob of two rings also ships the kit's
Input and Output, each of which goes to +24 dB. With both up, a sound
at full scale is 250 times over by the user's own asking, and no
honest plugin is under 16 then.

Eighteen effects passed anyway, for reasons that were not the
check's: a transformer or a valve saturates and so bounds its wet
path, and of the check's two random settings neither happened to
land a plugin's Mix low with both its levels high. Switchgear, built
on 16 December, drew Input at +19 dB, Output at +8 dB and Mix at 71%,
peaked at 26 on full-scale noise, and failed. That is 27 dB of gain
asked for and given: nothing was wrong with it. The run that built
it did not say the check was wrong. It put a lookahead limiter at
full scale on the plugin's output, which passed the check and cost
every user a millisecond of latency and a clamp on anything over
full scale, even with the Mix at nothing.

**Decided.** The bound is 16 times the gain the kit's Input and
Output ask for at the settings being tried (`checks::asked_gain`),
and never less than 16. Only those two settings count: they are the
kit's, they are levels and nothing else, and what they do is the
same in every plugin. A setting of a plugin's own that makes the
sound louder earns nothing, and neither does turning a level down.

**What this gives up.** With both levels up the check now passes a
peak of some thousands. That is what the user asked for and what a
host's own fader would give; the check was never what stood between
a user and a loud setting. What it still catches is what it was for:
a sum that runs away, a filter that rings up, a gain nobody asked
for, each of which is far over 24 dB past what the levels ask or is
not a number at all. Both are tested (`kit/test/tests/teeth.rs`): a
plain gain as loud as its levels ask passes, one forty times louder
is caught, and a setting of a plugin's own that shouts is caught as
before.

**Why not the alternatives.** Leaving the check alone keeps it a
matter of luck, and the next plugin to draw badly meets it the same
way. Linking the levels in the check's settings would hide the case
and not answer it. A limiter in the kit for every plugin would be
the same mistake made eighteen times.

By the rule in `docs/daily-run.md` this is a kit change in a pull
request of its own, and no plugin ships on it the same day:
Switchgear loses its limiter in a release of its own after this.
