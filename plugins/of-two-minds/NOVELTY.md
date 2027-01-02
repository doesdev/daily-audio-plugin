# What is new about Of Two Minds

## What is new

Of Two Minds is an echo with two crowds of repeats, one on the left and one on the right, that can come to opposite minds about the same beat. Every voice of each crowd answers the sound once a beat, a little early or late; once a beat, each moves towards the others by how far out of step it is, pulled hard by its own crowd and faintly by the other, and it hears them all a little late. Pulled so, two crowds that are the same in every way need not do the same: one side can close up into a single clean repeat while the other stays out of step, its voices in two or three bunches that swing towards each other and apart, so that it swells towards agreeing and falls away again; and which side agrees is not set by anyone. Across how hard they hear each other, they agree together, part, or come undone together. Nothing is random: the same settings from the same start always go the same way. Every repeat is the sound itself, not bent in pitch.

The rule is Abrams, Mirollo, Strogatz and Wiley's for two groups of the same oscillators (2008), in which the state they named a chimera was first solved: half a crowd in step and half not, with nothing to tell the halves apart. With a few voices a side, as here, the half that is not in step gathers into bunches rather than spreading evenly, which is how so few of the same oscillators behave; it is still never one. What was not found anywhere is sound put through it, or the two halves of the stereo field made its two groups.

## Nearest existing things

- **This line's own Slow Clap** (`plugins/slow-clap`): one crowd of echoes that fall into step by Kuramoto's rule, repeat by repeat, worked out once from the settings and the same for every sound. Here there are two, they are worked out as the song goes, a step a beat, and what they come to is a split no setting asks for. Slow Clap's way of playing the repeats is the kit's now and both stand on it.
- **Chimera states in two populations**, the papers: Abrams, Mirollo, Strogatz and Wiley, "Solvable model for chimera states of coupled oscillators" (https://arxiv.org/pdf/0806.0594); Panaggio and Abrams' review (https://arxiv.org/pdf/1403.6204); "Dynamics and stability of chimera states in two coupled populations of oscillators" (https://arxiv.org/pdf/1908.09938); chimeras with two phase lags (https://arxiv.org/pdf/1606.01871) and with delays (https://arxiv.org/pdf/1003.4345, https://arxiv.org/pdf/0905.1797). The mathematics, with no sound.
- **The Collective Rhythms Toolbox and Kuroscillators** (Lem, https://github.com/nolanlem/Kuroscillators), as Slow Clap found them: Kuramoto oscillators that trigger events or sound as tones, with nothing coming in to echo. No groups with a phase lag between them were described.
- **Eventide UltraTap** (https://www.soundonsound.com/reviews/eventide-ultratap-delay) and **Logic's Delay Designer** (https://support.apple.com/en-kg/guide/logicpro/lgcef18b8dc5/10.5/mac): the best known multitap echoes. Their taps are where they are put, by a curve or by hand; none moves by what the others do.
- **ToneCarver Boids** and **The Swarm** (Slow Clap's record): taps moved by a flock from outside the sound. The taps do not hear each other and do not part into two minds.
- **Stereo echoes that differ on each side** (ping pong, a time a side): two lines set apart by hand. Here the two sides are set alike, and it is what they do that parts them.

## Where I looked

- The web, by what it does: "chimera state Kuramoto two populations audio plugin sonification delay", "chimera coupled oscillators music rhythm generator stereo two groups synchronized incoherent", "chimera state sonification music composition Max MSP SuperCollider", "Kuramoto delay plugin stereo two crowds echoes synchronize left right". Papers on chimeras came back, and the sonification of the logistic map and of other chaos; nothing that puts a chimera to sound.
- Patents by technique: "audio delay taps times set by coupled phase oscillators synchronization groups". Phase locked loops came back, and the delayed coupling paper below; nothing on point. The search was of the web's index and not of a patent office's own.
- The papers Slow Clap's run read on coupled oscillators in music (NIME, ICMC, SMC), and the multitap echoes it checked (UltraTap, PSP 608, Deleight, TTAP, Ripple Delay, Sirial, Delay Designer, Tapographic).
- Not read: a paper at SMC 2019 (https://www.smc2019.uma.es/articles/P3/P3_09_SMC2019_paper.pdf), which came up for the search on chimeras and whose site said it was down for maintenance, as it was when Slow Clap's run tried it.

## What would change this

- An echo, a delay or a granular effect whose taps or grains are two groups of oscillators coupled more within than across, with a lag, so that one group can lock and the other not.
- A piece or an installation that plays a chimera as rhythm: that would be the idea on a sound of its own, and what would be left here is the echo.
- The SMC 2019 paper, read, turning out to be about such groups.

## Against the best of its kind

The kind is a multitap echo, and the best are Eventide UltraTap and Logic's Delay Designer (`benchmark.json`).

- **The picture**: exceeds. Two dials, one a side, each voice of the crowd a mark at where in the beat it claps, and a hand from the middle as long as the crowd is agreed; under them, how agreed each side has been over the last seconds, as two lines, so a side that breathes is seen to. Delay Designer shows where its taps are; nothing in it moves by itself, so there is nothing of this to show.
- **Precision**: meets, with every setting a kit value and the beat in ms or as a note of the host's tempo.
- **Compare and recover**: meets, with the kit's undo, redo and A/B, saved with the project. Where the crowds stand is not a setting: comparing two settings means hearing the crowds go where each takes them from the start.
- **Explains itself**: meets: every setting has a line in the foot, and the glass says in words which side agrees.
- **Fits the screen**: meets: the page scales and lays out to the window.
- **Character**: meets: the house look, the two dials in ink and purple only for what is held.
- **Presets**: under: a handful of its own, where UltraTap ships a library.
