# The boards of Hindsight's editor, in the house hand (design/canvas): one
# .dc.html a board, 860 by 600, written to project/ beside this file.
import json, math, os, random

os.chdir(os.path.dirname(os.path.abspath(__file__)))
DARK = dict(ground='#0B0B0D', glass='#17171A', edge='#25252A', sheet='#28282D', ink='#F4F4F6', soft='#A3A3AE', track='#3D3D45',
            touch='#B3A1FF', gink='#F4F4F6', gsoft='#9494A0', gline='#34343B', gdim='#5A5A64', gtouch='#B3A1FF',
            shadow='0 -12px 30px -10px rgba(0,0,0,0.7), 0 0 0 1px #34343B', pill='#4A4A53')
LIGHT = dict(DARK, ground='#D9D9DE', glass='#151518', edge='transparent', sheet='#F6F6F8', ink='#151518', soft='#5B5B66', track='#DADAE0',
             touch='#6142D6', shadow='0 -10px 30px -12px rgba(0,0,0,0.45)', pill='#B9B9C2')

def levels(seed, kind):
    # 100 slices of 40 ms: a bus as sent and as found, in dB under the top of the lane
    random.seed(seed); sent, found = [], []
    for i in range(100):
        beat = i % 12
        if kind == 'strikes':
            shape = {0: (0, 3.4), 1: (-9, 1.6), 2: (-17, 0.8), 6: (-3, 2.6), 7: (-12, 1.2), 8: (-20, 0.6), 3: (-19, 0.5), 9: (-19, 0.5)}
            s, took = shape.get(beat, (-31, 0.3))
            s += random.uniform(-1.2, 1.2) if beat not in (0, 6) else random.uniform(-0.6, 0.3)
            took += random.uniform(-0.25, 0.25)
        else:
            s = -8 + 1.5 * math.sin(i / 9.0) + random.uniform(-0.4, 0.4)
            took = {0: 5.5, 1: 4.2, 2: 2.6, 3: 1.4, 6: 3.0, 7: 2.0, 8: 1.0}.get(beat, 0.5) + random.uniform(-0.2, 0.2)
        sent.append(s); found.append(s - took)
    return sent, found

def lane(t, y, name, reads, note, kind, seed, back=0.0, edge=0.0, touched=None, empty=None, w=600, h=78):
    o = []
    o.append(f'<text x="0" y="{y+11}" fill="{t["gink"]}" font-size="12" font-weight="500">{name}</text>')
    o.append(f'<text x="{38 if len(name) < 6 else 44}" y="{y+11}" fill="{t["gsoft"]}" font-size="12">{reads}</text>')
    o.append(f'<text x="{w}" y="{y+11}" fill="{t["gsoft"]}" font-size="12" text-anchor="end">{note}</text>')
    top, base = y + 34, y + 34 + h
    o.append(f'<path d="M0 {base+0.5}H{w}" stroke="{t["gline"]}" stroke-width="1"/>')
    if empty:
        o.append(f'<text x="{w/2}" y="{top + h/2 + 4}" fill="{t["gsoft"]}" font-size="13" text-anchor="middle">{empty}</text>')
        return ''.join(o)
    sent, found = levels(seed, kind)
    ypx = lambda db: top + 4 + min(h - 6, max(0.0, -db) * (h - 4) / 26.0)
    for i, (s, f) in enumerate(zip(sent, found)):
        x = i * 6
        out = f + back * (s - f)
        # as sent is the dim column behind; what comes out is solid ink in front of it, so the dim that shows
        # is what the chain took. What Back gives again is purple while it is held.
        o.append(f'<rect x="{x}" y="{ypx(s):.1f}" width="4" height="{max(0.5, base - ypx(s)):.1f}" fill="{t["gdim"]}"/>')
        o.append(f'<rect x="{x}" y="{ypx(f):.1f}" width="4" height="{max(0.5, base - ypx(f)):.1f}" fill="{t["gink"]}"/>')
        if back and ypx(f) - ypx(out) > 0.8:
            o.append(f'<rect x="{x}" y="{ypx(out):.1f}" width="4" height="{ypx(f) - ypx(out):.1f}" fill="{t["gtouch"] if touched == "back" else t["gink"]}"/>')
        if edge and kind == 'strikes' and i % 12 in (0, 6):
            cy = min(ypx(out), ypx(s)) - 4 - edge * 1.5
            c = t["gtouch"] if touched == "edge" else t["gink"]
            o.append(f'<path d="M{x+2} {min(ypx(out), ypx(s))-2:.1f}V{cy:.1f}" stroke="{c}" stroke-width="1.5"/><circle cx="{x+2}" cy="{cy:.1f}" r="2.6" fill="{c}"/>')
    return ''.join(o)

def value(t, name, number, unit, fill, touched=False, bipolar=None, soft=False):
    c = t['touch'] if touched else (t['soft'] if soft else t['ink'])
    bar = (f'<div style="position: absolute; left: {min(fill, bipolar)}%; width: {abs(fill - bipolar)}%; height: 3px; border-radius: 2px; background: {c}"></div><div style="position: absolute; left: {bipolar}%; top: -3px; width: 1px; height: 9px; background: {t["soft"]}"></div>'
           if bipolar is not None else f'<div style="position: absolute; left: 0; width: {fill}%; height: 3px; border-radius: 2px; background: {c}"></div>')
    return f'''<div style="display: flex; flex-direction: column; gap: 8px">
<div style="font-size: 13px; color: {t['touch'] if touched else t['soft']}; font-weight: 400">{name}</div>
<div style="font-size: 34px; font-weight: 500; letter-spacing: -0.04em; line-height: 1; color: {c}; white-space: nowrap">{number}<span style="font-size: 13px; letter-spacing: 0"> {unit}</span></div>
<div style="position: relative; height: 3px; border-radius: 2px; background: {t['track']}">{bar}</div>
</div>'''

def tab(t, name, on, bars):
    c = t['ink'] if on else t['soft']
    icon = ''.join(f'<div style="width: 4px; height: {b}px; border-radius: 2px; background: {c}; opacity: {1 if on else 0.6}"></div>' for b in bars)
    return f'''<div style="display: flex; flex-direction: column; gap: 5px; flex: 1"><div style="display: flex; align-items: flex-end; gap: 3px; height: 14px">{icon}</div>
<div style="font-size: 14px; font-weight: 500; color: {c}">{name}</div><div style="height: 3px; border-radius: 2px; background: {t['ink'] if on else t['track']}"></div></div>'''

def pill(t, name, on=False):
    if on: return f'<button style="height: 36px; padding: 0 14px; border: 0; border-radius: 18px; background: {t["ink"]}; color: {t["sheet"]}; font-size: 13px; font-weight: 500; white-space: nowrap">{name}</button>'
    return f'<button style="height: 36px; padding: 0 14px; border: 1px solid {t["pill"]}; border-radius: 18px; background: transparent; color: {t["ink"]}; font-size: 13px; font-weight: 500; white-space: nowrap">{name}</button>'

def board(title, t, said, lanes, tabs, values, hear, hint, meters=('-9', '-9')):
    svg = f'<svg role="img" aria-label="{title}" viewBox="0 0 600 262" style="width: 600px; height: 262px; flex-shrink: 0">' + ''.join(lanes) + '</svg>'
    return f'''<!doctype html>
<html lang="en">
<head>
<meta charset="utf-8">
<title>{title}</title>
<script src="./support.js"></script>
</head>
<body>
<x-dc>
<helmet>
<link href="https://fonts.googleapis.com/css2?family=Bricolage+Grotesque:opsz,wght@12..96,400;12..96,500;12..96,600&display=swap" rel="stylesheet">
<style>
body{{margin:0}}
button{{font:inherit;cursor:pointer}}
</style>
</helmet>
<div style="width: 860px; height: 600px; box-sizing: border-box; background: {t['ground']}; font-family: 'Bricolage Grotesque', sans-serif; color: {t['gink']}; position: relative; overflow: hidden">
<div style="position: absolute; left: 18px; top: 18px; width: 824px; height: 394px; box-sizing: border-box; border-radius: 28px; background: {t['glass']}; border: 1px solid {t['edge']}; color: {t['gink']}; padding: 16px 26px 76px; display: flex; flex-direction: column; gap: 4px">
<div style="display: flex; align-items: center; gap: 12px; height: 40px">
<div style="font-size: 26px; font-weight: 600; letter-spacing: -0.03em; font-style: italic">DAP</div>
<div style="font-size: 14px; font-weight: 500; color: {t['gtouch']}">Hindsight</div>
<div style="font-size: 13px; color: {t['gsoft']}">{said}</div>
<div style="flex-grow: 1"></div>
<div style="font-size: 12px; color: {t['gsoft']}">dim: as it was sent</div>
</div>
<div style="display: flex; gap: 20px; flex-grow: 1"><div style="display: flex; flex-direction: column; justify-content: flex-end; gap: 10px; flex-grow: 1; padding-bottom: 6px"><div><div style="font-size: 12px; color: {t['gsoft']}">In</div><div style="font-size: 26px; font-weight: 500; letter-spacing: -0.03em">{meters[0]}<span style="font-size: 12px; color: {t['gsoft']}"> dB</span></div></div><div><div style="font-size: 12px; color: {t['gsoft']}">Out</div><div style="font-size: 26px; font-weight: 500; letter-spacing: -0.03em">{meters[1]}<span style="font-size: 12px; color: {t['gsoft']}"> dB</span></div></div></div>{svg}</div>
</div>
<div style="position: absolute; left: 44px; top: 344px; width: 772px; height: 236px; box-sizing: border-box; border-radius: 26px; background: {t['sheet']}; color: {t['ink']}; padding: 14px 26px 14px; display: flex; flex-direction: column; gap: 10px; box-shadow: {t['shadow']}">
<div style="display: flex; gap: 22px">{''.join(tabs)}</div>
<div style="display: grid; grid-template-columns: repeat(4, minmax(0, 1fr)); gap: 22px; flex-grow: 1; align-items: center">{''.join(values)}</div>
<div style="display: flex; align-items: center; gap: 8px; min-height: 36px"><div style="font-size: 13px; color: {t['soft']}; margin-right: 4px">Hear</div>{''.join(hear)}<div style="flex-grow: 1; font-size: 12px; color: {t['soft']}; line-height: 1.35; margin-left: 10px">{hint}</div></div>
</div>
</div>
</x-dc>
<script type="text/x-dc" data-dc-script data-props='{{"$preview":{{"width":860,"height":600}}}}'>
class Component extends DCLogic {{
renderVals() {{
return {{}};
}}
}}
</script>
</body>
</html>
'''

def make(name, title, t, key=1, back=(0, 0), edge=(0, 0), touched=None, state=None, hint=None, hear=0):
    k1 = dict(name='Key 1', reads='strikes, in time', note='the chain takes 2.6 dB more off its hits than off the rest', kind='strikes', seed=3)
    k2 = dict(name='Key 2', reads='holds, in time', note='dips 5.5 dB under each of key 1\'s hits', kind='holds', seed=5)
    if state == 'late':
        k1['reads'] = 'strikes, 11 samples behind the mix'; k1['note'] = 'not made up for: its hits are found late'
        k2 = dict(name='Key 2', reads='', note='', kind='holds', seed=5, empty='Nothing is on the second side input.')
    lanes = [lane(t, 0, back=back[0] / 100, edge=edge[0], touched=touched if key == 1 else None, **k1),
             lane(t, 132, back=back[1] / 100, edge=edge[1], touched=touched if key == 2 else None, **k2)]
    tabs = [tab(t, 'Key 1', key == 1, (4, 14, 6, 10)), tab(t, 'Key 2', key == 2, (10, 9, 11, 10)), tab(t, 'Out', key == 3, (12, 7))]
    b, e = back[key - 1], edge[key - 1]
    values = [value(t, 'Back', f'{b}', '%', b / 1.5, touched == 'back'), value(t, 'Edge', f'{e:.1f}', 'dB', e / 12 * 100, touched == 'edge'),
              value(t, 'Above', '4.0', 'kHz', 55, soft=(e == 0)), value(t, 'Level', '0.0', 'dB', 50, bipolar=50)]
    hears = [pill(t, n, i == hear) for i, n in enumerate(['All', 'As found', 'As sent', 'The rest'])]
    said = 'what the chain did to a bus, and some of it back'
    open(f'project/{name}.dc.html', 'w').write(board(title, t, said, lanes, tabs, values, hears, hint or 'Drag a number to change it. Shift for fine. Double-click it to type one, or its line for the default.'))

make('Main', 'At rest: each bus as it was sent, dim, and as it was found', DARK)
make('Back', 'Back held: what the chain took off the hits, given back', DARK, back=(70, 0), touched='back',
     hint='Back: how much of what the chain took off this bus it is given again. At 100 it is as loud, moment by moment, as it was sent; past that, more.')
make('Edge', 'Edge held: the tops of the hits lifted', DARK, back=(70, 0), edge=(6.0, 0), touched='edge',
     hint='Edge: the hits of this bus above 4.0 kHz, raised. It costs 0.1 dB of peak here: the peaks are in the low end.')
make('Bass', 'Key 2, the bass: its dip under each hit filled in', DARK, key=2, back=(70, 100), edge=(6.0, 0),
     hint='At 100 the bass no longer dips under key 1. Nothing else in the mix has moved.')
make('Late', 'A key that is behind, and a side input with nothing on it', DARK, state='late',
     hint='Key 1 reaches the plugin 11 samples after the mix does. Line the side input up in the host, or its hits are found late.')
make('Light', 'Light theme: the sheet turns, the glass stays', LIGHT, back=(70, 0), edge=(6.0, 0))
canvas = {"v": 3, "createdOnFiles": {"v": 1, "at": "2026-12-08T23:50:00Z"}, "title": "Hindsight: what the chain did to a bus, and some of it back",
  "launch": {"view": "canvas"}, "pages": [],
  "boards": {f"{n}.dc.html": {"x": x, "y": y, "w": 860, "h": 600, "title": ti, "radius": 24} for n, x, y, ti in [
    ("Main", 0, 0, "At rest: each bus as sent, dim, and as found"), ("Back", 940, 0, "Back held: purple for what is given back"),
    ("Edge", 1880, 0, "Edge held: the tops of the hits lifted"), ("Bass", 0, 740, "Key 2: the bass's dip under each hit filled in"),
    ("Late", 940, 740, "A key that is behind, and an empty side input"), ("Light", 1880, 740, "Light theme")]},
  "order": ["Main.dc.html", "Back.dc.html", "Edge.dc.html", "Bass.dc.html", "Late.dc.html", "Light.dc.html"],
  "notes": {
    "head": {"x": 0, "y": -300, "text": "Hindsight: what the chain did to a bus, and some of it back", "kind": "title1", "maxW": 2740},
    "n1": {"x": 0, "y": 1480, "w": 540, "text": "It sits at the end of a master chain with the drum bus and the bass bus sent to its two side inputs. It finds each in the finished mix, as it sits there after everything, and so it has both ends: the bus as it left and the bus as it arrived. Nothing that guesses stems from a mix has the first. The picture is that pair, for each key, over the last four seconds: dim for as sent, solid for as found, and the dim that shows is what the chain took."},
    "n2": {"x": 620, "y": 1480, "w": 540, "text": "Two things to do with it, each for one bus and nothing else. Back gives a bus again what the chain took off it, moment by moment: at 100 it is as loud as it was sent, and past 100 more. Edge lifts only the tops of its hits, above a pitch: on the owner's print 6 dB above 4 kHz costs 0.1 dB of peak, where 3 dB of the whole hits costs 1.8. Level is a plain trim after the glue. Hear plays the mix, the bus as found, the bus as sent, or everything but the bus."},
    "n3": {"x": 1240, "y": 1480, "w": 540, "text": "To decide. The keys are not named: each says what it reads as (strikes, holds) and whether it is in time. Mine, to change if wrong: the name; Back to 150; Edge to 12 dB from 1 to 8 kHz, starting at 4; one squeeze read for both keys, each with its own Back; Mix, level matching and Output under Out. Not drawn: what the chain did to each bus's tone, which the fit also knows and a second picture could show."}},
  "designSystems": []}
json.dump(canvas, open('project/canvas.json', 'w'))
print('made', len(open('project/Main.dc.html').read()))
