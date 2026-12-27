# Themes

A theme changes how a product on the kit looks without moving, resizing or renaming anything. The design it serves was settled with the owner on 20 December 2026: colour and glow are a theme's to set, the way an editor of code or a terminal takes one; type, windows, scaling and the elements are the same for everyone.

## The jobs

A theme names colours by the job they do, not by where they are drawn.

| Job | What it is | In `kit.css` |
|---|---|---|
| ground | behind the window | `--ground` |
| glass | the picture and the header | `--glass` |
| sheet | where the settings live | `--sheet` |
| ink | words and numbers | `--ink`, `--g-ink` on the glass |
| soft | labels and help | `--soft`, `--g-soft` |
| chosen | the picked option | `--chosen`, `--g-chosen`, and what is written on them, `--on-chosen`, `--on-g-chosen` |
| touch | what is being moved | `--touch`, `--g-touch` |
| live | what is listening or playing | not yet: nothing in the kit draws it |
| alert | a level over, a warning | `--alert` |
| glow | light round what is chosen | `--glow` |

Everything else the page draws with (tracks, edges, the glass's own lines) follows from the theme's `base`, dark or light, unless the theme names it.

In our own two themes chosen is ink and glow is nothing: purple stays what is being touched (`docs/design.md`). A product may ship a theme where that is not so, and a person may choose it.

## A theme is a file

A person's own themes are plain JSON files in a `themes` folder beside the choices file: `%LOCALAPPDATA%\doesdev\themes` on Windows. The folder is not made until it is wanted: Open the folder, in Settings under Look, makes it and shows it. A theme's file let go of anywhere on an editor is put in the folder and worn, or the editor says why it is not one; it goes over no other (`takeTheme`).

```json
{
  "name": "Harbour",
  "base": "dark",
  "colours": {
    "ground": "#0A0B0E",
    "glass": "#101117",
    "sheet": "#1D1813",
    "ink": "#ECE8F0",
    "soft": "#A39A90",
    "chosen": "#C86BFF",
    "touch": "#C86BFF",
    "alert": "#FF6B57"
  },
  "glow": { "size": 18, "strength": 0.55 }
}
```

- `name` is what Settings calls it: 1 to 32 letters, and not Light, Dark, System, Auto or Match (which Auto was called before).
- `base` is `dark` or `light`: which of ours fills in whatever the theme does not name.
- `colours` are by job, each six hex digits. Beside the jobs in the table, a theme may set the finer `track`, `edge`, `glass-ink`, `glass-soft`, `glass-line` and `glass-pill`.
- `glow` is light round what is chosen, in the chosen colour: a `size` up to 40 and a `strength` from 0 to 1.

What is written on the chosen colour is not the theme's to say: it is the theme's ink or its sheet, whichever reads better there.

A theme is chosen in Settings, under Theme, beside Light, Dark and Auto, which follows the computer, and holds for every editor of ours in every host, as those do. Theme is for, under it, has the choice be this plugin's alone (kept as `theme.<plugin>`), and Every plugin gives it back. One added or mended while an editor is open shows within a couple of seconds.

## Made on the page

Make a theme, in Settings under Look, opens a drawer with every job and its colour: one is picked or typed, the editor beside it is drawn in it at once, and Keep it writes the file and puts the theme on. With a theme of a person's own on, the same button changes that one. Ours, on a row, leaves that job to the base. Under a new name it is one more theme, and the first stays as it was; put away without being kept, nothing has changed.

The page holds no rule of its own about what a theme may be. Each change is sent as `{ type: 'theme-try', theme }` and `kit_webui::themes` answers with what to draw, or with why it cannot be a theme, in words; the last that could be stays up meanwhile. `theme-save` is refused where the name is another theme's, ours or a product's.

## A product's own theme

A product may ship themes as its own: `const THEMES: &[&str] = &[include_str!("../themes/house.json")];` on its `Plugin`, each the text of a theme file as above. They are read and checked the same way, come first in Settings, and keep their names: a person's file cannot take one. The first is the look the product opens in until a person chooses another, and the one "Match" goes back to. One that cannot be taken is left out and said, as "built in", so its maker finds out from the tests and not from a person.

The choice of theme is still one for every product of ours: a person who chooses Dark has Dark everywhere, a product with its own look included, unless they have given that product a theme of its own.

## What is refused

The folder is anyone's to write in, so it is read with care (`kit_webui::themes`), on the editor's own thread and never when a plugin is made or scanned. A file is left out, with the reason kept for its writer, when:

- it is not JSON, or has anything in it that is not part of a theme;
- a colour is anything but six hex digits, so nothing but a plain colour ever reaches the page, which checks the same again;
- its ink cannot be read on its sheet, or the glass's ink on its glass (4.5 to 1), its soft on its sheet (3 to 1), or nothing of its own can be read on its chosen colour;
- it is larger than 16 KB, or there are already 64 themes, or another theme has its name.

## Where it stands

1. Done: every colour in `kit.css` has a name, and chosen, alert and glow are jobs. The kit's pictures are the same to the pixel in both themes.
2. Done: a person's own themes, read from the folder, checked, offered in Settings and followed by every open editor.
3. Done: Settings is a drawer (`docs/design.md`, "The drawer"), and its Look tab says which theme files were left out, why, and where the folder is.
4. Done: a product ships themes as its own and opens in the first.
5. Done: a choice of theme for one product and not the rest, and a button that opens the folder.
6. Done: a theme is made and changed on the page ("Made on the page", below).
7. Not yet: live as a job anything draws, and a level's zones as jobs.

## A rule for whoever writes a page

No colour is written where it is used. A plugin's page takes the kit's names; a colour only that plugin has is declared once, by name, at the top of its stylesheet, so a theme can reach it later.
