# 0020: A side works on the host's own thread

2026-12-25

A plugin that holds others (`0019`) has to make them, start them, save them and show them on the thread the host made it on. A side (`0014`) is ticked on a thread of its own. The host does call a plugin on the right one, when it opens and saves a project, but neither comes when a person picks something from a list, or when a held plugin asks for something. And what is held decides how late the plugin is, where until now only settings could.

## Decided

1. **A side leaves an errand** (`Hand::on_main`, and `Hand::main` for a thread of its own), and it is done on the thread that made the instance. Never on another: a host that calls from the wrong one finds nothing done.

2. **Each format wakes that thread in its own way.** A CLAP asks its host to be called back, which the format is made for. VST3 has nothing for it, so there the instance makes a window of no size that is only sent messages. It is made only for a plugin with a side. Off Windows a VST3 waits for the host's next save, open or setting up: nothing of ours ships there.

3. **Nothing is held while an errand is done.** Another maker's plugin may put up a box of its own, and the host's messages then run under it, the editor's among them. If the side were held, the first of those to reach for it would stop the host for good. So errands do not hold it, and one that comes round again under itself does nothing.

4. **What belongs to one thread is kept in a `Home`**, which any thread may hold and only its own gets into. Let go of on another thread it is left alive, for the reason a held plugin is.

5. **A side says how late what it made is** (`Hand::later`), and that joins the key of the settings: a change in either has the host asked to start the plugin again, once. Whoever can ask is told at once, so it is asked with the editor shut and nothing playing, where a setting's change is found at the next block. The plugin has to stay as late as it was until it is started again. A side that is less late than it was has nobody asked: starting again is heard, and a few milliseconds of waiting are not. That is taken up when the host next starts the plugin.

6. **A side may make the copies for a trial** (`Side::copier`). A copy is otherwise the plugin with no side, and one that holds others would be measured as if it held none.

## What this gives up

- An errand waits for the host. One that never runs its messages, while it renders say, does it when it next calls.
- A thread that waits for an errand (`Main::fetch`) must not be the side's own while it is being called. That is written down and not made impossible.
