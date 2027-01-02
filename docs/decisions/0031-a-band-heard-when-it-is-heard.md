# 0031: A band is heard when it is heard

2027-01-02

`each_band_has_the_mix_it_was_given` puts a steady tone through a plugin twice, once with its Mix set by band (the low band whole, the high at nought) and once with the plain Mix at 100%, and asks that as much of the tone comes out of each. It read both over the same samples of what came out. With linear phase the bands are late, and tell the host so; the host moves that track back by as much. So the check held the banded run to a moment of the sound some milliseconds before the moment it held the plain run to.

For every plugin until 2 January 2027 that made no difference: what they do to a steady tone does not change from one moment to the next. Of Two Minds is an echo whose repeats move every beat, so how much of a tone its echoes keep changes with the moment. Through the bands it read 0.19814, and through the plain Mix 0.20542 over the same samples, and 0.19814 over the samples 240 earlier, 240 being the latency the bands told. The plugin was right, as a host plays it, and the check was not.

## Decided

1. **Each run is read where a host hears it.** What comes out is read from as many samples on as the plugin says it is late, over the middle half of the second second, and the two are compared there. A plugin with no latency is read as before, a quarter of a second sooner, over as long, in a tone that has long since settled.

2. **Nothing is looser.** The tolerance is the 1% it was, the tone and the borders are the same, and a band at nought is still held to giving the tone back to 1%. A plugin that reported a latency it did not have would now be read at the wrong moment and fail where it passed, which is a failure this check should have caught anyway.

3. **Not the plugin's to meet.** The other way round was to have the plugin's repeats move with what comes out rather than with what goes in, which would put them a latency out of step with the song in the host for as long as the bands were on. That is the check meeting the plugin by changing the sound for everyone.

## Not known

Only Of Two Minds has been seen to need it. Every plugin with a Mix by band is held to the changed check in CI.
