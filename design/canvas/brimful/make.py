# The boards of the limiter's editor, in the house hand (design/canvas): one
# .dc.html a board, 860 by 600, written to project/ beside this file.
import json, math, os, random

os.chdir(os.path.dirname(os.path.abspath(__file__)))
DARK = dict(ground='#0B0B0D', glass='#17171A', edge='#25252A', sheet='#28282D', ink='#F4F4F6', soft='#A3A3AE', track='#3D3D45',
            touch='#B3A1FF', gink='#F4F4F6', gsoft='#9494A0', gline='#34343B', gdim='#5A5A64', gtouch='#B3A1FF',
            shadow='0 -12px 30px -10px rgba(0,0,0,0.7), 0 0 0 1px #34343B', pill='#4A4A53',
            green='#3FBF7F', yellow='#E8C547', orange='#E8893A', red='#E5534B', zoff='#3A3A40')
LIGHT = dict(DARK, ground='#D9D9DE', glass='#151518', edge='transparent', sheet='#F6F6F8', ink='#151518', soft='#5B5B66', track='#DADAE0',
             touch='#6142D6', shadow='0 -10px 30px -12px rgba(0,0,0,0.45)', pill='#B9B9C2')

W = 500      # the picture's width
N = 64       # columns: 62.5 ms each, the last four seconds
BEAT = 8     # columns to a beat: 120 a minute

def band_levels(seed, kind):
    # A band's peak level in each 50 ms, in dB against its mark: a made bar
    # of a loud mix, as the owner's loudest minute is shaped.
    random.seed(seed); out = []
    for i in range(N):
        b = i % BEAT; beat = (i // BEAT) % 4
        if kind == 'low':
            # a kick on every beat over a bass that holds
            v = {0: 8.5, 1: 5.0, 2: 2.0}.get(b, -1.0 + 1.6 * math.sin(i / 4.0)) + random.uniform(-0.8, 0.8)
        elif kind == 'middle':
            # a snare on two and four over a voice
            snare = beat in (1, 3)
            v = ({0: 5.5, 1: 2.0}.get(b, -6.0) if snare else -7.0 + 2.5 * math.sin(i / 3.0)) + random.uniform(-1.0, 1.0)
        else:
            # hats on the half beat
            v = ({0: 3.5, 4: 2.5}.get(b, -9.0)) + random.uniform(-1.2, 1.2)
        out.append(v)
    return out

def ride(levels, how_far, fall_db=3.2):
    # what the band's gain leaves of it: its follower falls about 2.6 dB a
    # column at a 120 ms release, and the gain brings what is over the mark
    # back by how far of the way
    env, outs, taken = -99.0, [], []
    for v in levels:
        env = max(v, env - fall_db)
        cut = how_far * max(0.0, env)
        outs.append(v - cut); taken.append(cut)
    return outs, taken

def lane(t, y, name, reads, note, kind, seed, how_far, touched=None, hold=0.0, h=44, quiet=False):
    o = []
    note_c = t['gtouch'] if touched == 'hold' else t['gsoft']
    o.append(f'<text x="0" y="{y+11}" fill="{t["gink"]}" font-size="12" font-weight="500">{name}</text>')
    o.append(f'<text x="{len(name) * 7.2 + 8:.0f}" y="{y+11}" fill="{t["gsoft"]}" font-size="12">{reads}</text>')
    o.append(f'<text x="{W}" y="{y+11}" fill="{note_c}" font-size="12" text-anchor="end">{note}</text>')
    top, base = y + 18, y + 18 + h
    levels = band_levels(seed, kind)
    if quiet:
        levels = [v - 11.0 for v in levels]
    outs, taken = ride(levels, how_far)
    # 0 dB is the mark; the lane runs from 10 dB over it to 20 under
    ypx = lambda db: top + (10.0 - max(-20.0, min(10.0, db))) * h / 30.0
    o.append(f'<path d="M0 {base+0.5}H{W}" stroke="{t["gline"]}" stroke-width="1"/>')
    step = W / N
    for i, (v, out) in enumerate(zip(levels, outs)):
        x = i * step
        o.append(f'<rect x="{x:.1f}" y="{ypx(v):.1f}" width="{step - 2:.1f}" height="{max(0.5, base - ypx(v)):.1f}" fill="{t["gdim"]}"/>')
        c = t['gink']
        o.append(f'<rect x="{x:.1f}" y="{ypx(out):.1f}" width="{step - 2:.1f}" height="{max(0.5, base - ypx(out)):.1f}" fill="{c}"/>')
        if touched == 'ride' and v - out > 0.3:
            o.append(f'<rect x="{x:.1f}" y="{ypx(v):.1f}" width="{step - 2:.1f}" height="{ypx(out) - ypx(v):.1f}" fill="{t["gtouch"]}"/>')
    mark = t['gtouch'] if touched == 'mark' else t['gsoft']
    o.append(f'<path d="M0 {ypx(0):.1f}H{W}" stroke="{mark}" stroke-width="1" stroke-dasharray="3 3"/>')
    return ''.join(o), sum(taken[-3:]) / 3

def ceiling_strip(t, y, note, touched=None, h=24, quiet=False):
    # what the ceiling takes, hanging from its line: a little at each kick
    o = []
    c = t['gtouch'] if touched == 'ceiling' else t['gink']
    o.append(f'<text x="0" y="{y+11}" fill="{t["gink"]}" font-size="12" font-weight="500">Ceiling</text>')
    o.append(f'<text x="{W}" y="{y+11}" fill="{t["gsoft"]}" font-size="12" text-anchor="end">{note}</text>')
    top = y + 19
    o.append(f'<path d="M0 {top-0.5}H{W}" stroke="{c}" stroke-width="1.5"/>')
    random.seed(11); step = W / N
    for i in range(N):
        b = i % BEAT
        took = {0: 1.4, 1: 0.4}.get(b, 0.0) + (random.uniform(0.0, 0.3) if b in (0, 1) else 0.0)
        if took > 0.05 and not quiet:
            o.append(f'<rect x="{i * step:.1f}" y="{top + 1:.1f}" width="{step - 2:.1f}" height="{took / 3.0 * h:.1f}" fill="{t["gink"]}"/>')
    return ''.join(o)

def knob(t, drive, out_db, touched=False, linked=True):
    # the kit's one knob: input inside, output outside, each from the top
    def arc(r, turn):
        a = turn * 0.75 * math.pi
        x, y = 100 + r * math.sin(a), 100 - r * math.cos(a)
        large = 1 if abs(a) > math.pi else 0
        sweep = 1 if turn > 0 else 0
        return f'M100 {100 - r} A{r} {r} 0 {large} {sweep} {x:.1f} {y:.1f}', (x, y)
    def track(r):
        a = 0.75 * math.pi
        return f'M{100 + r * math.sin(-a):.1f} {100 - r * math.cos(-a):.1f} A{r} {r} 0 1 1 {100 + r * math.sin(a):.1f} {100 - r * math.cos(a):.1f}'
    ci = t['gtouch'] if touched else t['gink']
    pin, dot_in = arc(56, drive / 24.0)
    pout, dot_out = arc(80, out_db / 24.0)
    return f'''<div style="display: flex; flex-direction: column; align-items: center; gap: 2px; width: 146px">
<div style="font-size: 13px; color: {t['gsoft']}">Level</div>
<svg viewBox="8 8 184 184" style="width: 132px; height: 132px">
<path d="{track(80)}" fill="none" stroke="{t['gline']}" stroke-width="9" stroke-linecap="round"/>
<path d="{track(56)}" fill="none" stroke="{t['gline']}" stroke-width="9" stroke-linecap="round"/>
<path d="{pout}" fill="none" stroke="{t['gsoft']}" stroke-width="9" stroke-linecap="round"/>
<path d="{pin}" fill="none" stroke="{ci}" stroke-width="9" stroke-linecap="round"/>
<circle cx="{dot_out[0]:.1f}" cy="{dot_out[1]:.1f}" r="7" fill="{t['gsoft']}"/><circle cx="{dot_in[0]:.1f}" cy="{dot_in[1]:.1f}" r="7" fill="{ci}"/>
<path d="M100 8V18M100 34V40" stroke="{t['gsoft']}" stroke-width="2"/>
<text x="100" y="94" text-anchor="middle" font-size="15" fill="{t['gsoft']}">In</text>
<text x="100" y="118" text-anchor="middle" font-size="24" font-weight="500" fill="{ci}">{drive:+.1f}</text>
<circle cx="100" cy="166" r="17" fill="{t['gink'] if linked else 'none'}" stroke="{t['gline']}"/>
<path d="M94 166h12M92 161a5 5 0 0 0 0 10M108 161a5 5 0 0 1 0 10" stroke="{t['glass'] if linked else t['gink']}" stroke-width="2" fill="none" stroke-linecap="round"/>
</svg></div>'''

def meter(t, name, db):
    zones = [(-24, t['gink']), (-12, t['green']), (-6, t['green']), (-3, t['yellow']), (0, t['orange']), (99, t['red'])]
    lit = lambda z: db >= [-99, -24, -12, -6, -3, 0][z]
    segs = ''.join(f'<div style="flex: {f}; height: 6px; border-radius: 3px; background: {c if lit(i) else t["zoff"]}"></div>'
                   for i, (f, (_, c)) in enumerate(zip([7, 3, 2, 1.5, 1, 0.6], zones)))
    col = t['gink'] if db < -6 else (t['yellow'] if db < -3 else t['orange'])
    return f'''<div style="display: flex; flex-direction: column; gap: 4px; width: 104px">
<div style="font-size: 12px; color: {t['gsoft']}">{name}</div>
<div style="font-size: 26px; font-weight: 500; letter-spacing: -0.03em; line-height: 1; color: {col}">{db:.0f}<span style="font-size: 12px; color: {t['gsoft']}"> dB</span></div>
<div style="display: flex; gap: 3px">{segs}</div></div>'''

def value(t, name, number, unit, fill, touched=False, bipolar=None, soft=False):
    c = t['touch'] if touched else (t['soft'] if soft else t['ink'])
    bar = (f'<div style="position: absolute; left: {min(fill, bipolar)}%; width: {abs(fill - bipolar)}%; height: 3px; border-radius: 2px; background: {c}"></div><div style="position: absolute; left: {bipolar}%; top: -3px; width: 1px; height: 9px; background: {t["soft"]}"></div>'
           if bipolar is not None else f'<div style="position: absolute; left: 0; width: {fill}%; height: 3px; border-radius: 2px; background: {c}"></div>')
    return f'''<div style="display: flex; flex-direction: column; gap: 8px">
<div style="font-size: 13px; color: {t['touch'] if touched else t['soft']}; font-weight: 400">{name}</div>
<div style="font-size: 34px; font-weight: 500; letter-spacing: -0.04em; line-height: 1; color: {c}; white-space: nowrap">{number}<span style="font-size: 13px; letter-spacing: 0"> {unit}</span></div>
<div style="position: relative; height: 3px; border-radius: 2px; background: {t['track']}">{bar}</div>
</div>'''

def switch(t, name, on, said):
    return f'''<div style="display: flex; flex-direction: column; gap: 8px">
<div style="font-size: 13px; color: {t['soft']}">{name}</div>
<div style="display: flex; align-items: center; gap: 10px; height: 34px"><div style="width: 44px; height: 26px; border-radius: 13px; background: {t['touch'] if on else t['track']}; position: relative"><div style="position: absolute; top: 3px; left: {21 if on else 3}px; width: 20px; height: 20px; border-radius: 10px; background: {t['sheet']}"></div></div>
<div style="font-size: 14px; color: {t['ink']}">{said}</div></div>
<div style="height: 3px"></div></div>'''

def tab(t, name, on, bars):
    c = t['ink'] if on else t['soft']
    icon = ''.join(f'<div style="width: 4px; height: {b}px; border-radius: 2px; background: {c}; opacity: {1 if on else 0.6}"></div>' for b in bars)
    return f'''<div style="display: flex; flex-direction: column; gap: 5px; flex: 1"><div style="display: flex; align-items: flex-end; gap: 3px; height: 14px">{icon}</div>
<div style="font-size: 14px; font-weight: 500; color: {c}">{name}</div><div style="height: 3px; border-radius: 2px; background: {t['ink'] if on else t['track']}"></div></div>'''

def pill(t, name, on=False):
    if on: return f'<button style="height: 36px; padding: 0 14px; border: 0; border-radius: 18px; background: {t["ink"]}; color: {t["sheet"]}; font-size: 13px; font-weight: 500; white-space: nowrap">{name}</button>'
    return f'<button style="height: 36px; padding: 0 14px; border: 1px solid {t["pill"]}; border-radius: 18px; background: transparent; color: {t["ink"]}; font-size: 13px; font-weight: 500; white-space: nowrap">{name}</button>'

def board(title, t, name, lanes, tabs, values, hear, hint, meters, knob_html, foot, sh=256):
    # sh: the picture's height. The first boards are 256 tall; a fourth
    # lane makes it taller, into the room the sheet leaves.
    svg = f'<svg role="img" aria-label="{title}" viewBox="0 0 {W} {sh}" style="width: {W}px; height: {sh}px; flex-shrink: 0">' + ''.join(lanes) + \
          f'<text x="0" y="{sh - 2}" fill="{t["gsoft"]}" font-size="12">{foot}</text></svg>'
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
<div style="position: absolute; left: 18px; top: 18px; width: 824px; height: 394px; box-sizing: border-box; border-radius: 28px; background: {t['glass']}; border: 1px solid {t['edge']}; color: {t['gink']}; padding: 14px 22px 76px; display: flex; gap: 14px">
<div style="display: flex; flex-direction: column; gap: 6px; width: 270px; flex-shrink: 0">
<div style="display: flex; flex-direction: column; align-items: flex-start; height: 58px">
<div style="font-size: 30px; font-weight: 600; letter-spacing: -0.03em; font-style: italic; line-height: 1">DAP</div>
<div style="font-size: 14px; font-weight: 500; color: {t['gtouch']}">{name}</div>
</div>
<div style="display: flex; gap: 8px; align-items: flex-start">{knob_html}<div style="display: flex; flex-direction: column; gap: 14px; padding-top: 22px">{meters}</div></div>
</div>
{svg}
</div>
<div style="position: absolute; left: 44px; top: 344px; width: 772px; height: 236px; box-sizing: border-box; border-radius: 26px; background: {t['sheet']}; color: {t['ink']}; padding: 14px 26px 14px; display: flex; flex-direction: column; gap: 10px; box-shadow: {t['shadow']}">
<div style="display: flex; gap: 22px">{''.join(tabs)}</div>
<div style="display: grid; grid-template-columns: repeat({len(values)}, minmax(0, 1fr)); gap: {22 if len(values) < 5 else 16}px; flex-grow: 1; align-items: center">{''.join(values)}</div>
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

NAME = 'Brimful'
HELP = 'Drag a number to change it. Shift for fine. Double-click it to type one, or its line for the default.'

def make(file, title, t, tab_on='Ride', how_far=75, hold=0, touched=None, hint=None, hear=0, quiet=False,
         ceiling=-1.0, drive=3.9, true_peak=True, meters=(-3, -1)):
    hf = how_far / 100.0
    notes = {
        'low': 'sits 0.6 dB under where it was' if hold < 50 else 'given back its place: 0.1 dB under',
        'middle': 'sits 2.3 dB over' if hold < 50 else '0.2 dB over',
        'top': 'sits 3.1 dB over' if hold < 50 else '0.3 dB over'}
    if quiet:
        notes = dict(low='', middle='', top='')
    lanes, offs = [], []
    for k, (nm, reads, kind, seed) in enumerate([('Low', 'to 250 Hz, pushed 4.1 dB', 'low', 3),
                                                  ('Middle', 'to 3.5 kHz, pulled 0.5 dB', 'middle', 5),
                                                  ('Top', 'pushed 2.2 dB', 'top', 7)]):
        drawn, off = lane(t, k * 66, nm, reads, notes[kind], kind, seed, hf, touched=touched, quiet=quiet)
        lanes.append(drawn); offs.append(off)
    tp = 'true peak' if true_peak else 'by the sample'
    lanes.append(ceiling_strip(t, 200, f'{ceiling:.1f} dB, {tp}: held to -1.01, never over' if not quiet else 'nothing to take', touched=touched, quiet=quiet))
    tabs = [tab(t, 'Ride', tab_on == 'Ride', (4, 12, 7, 10)), tab(t, 'Bands', tab_on == 'Bands', (12, 8, 5)), tab(t, 'Ceiling', tab_on == 'Ceiling', (3, 3, 12))]
    if tab_on == 'Ride':
        values = [value(t, 'Ride', f'{how_far}', '%', how_far, touched == 'ride'), value(t, 'Round', '15', '%', 15),
                  value(t, 'Rise', '0.30', 'ms', 20), value(t, 'Fall', '120', 'ms', 45)]
    elif tab_on == 'Bands':
        values = [value(t, 'Low', '+4.1', 'dB', 67, touched == 'mark', bipolar=50), value(t, 'Middle', '-0.5', 'dB', 48, bipolar=50),
                  value(t, 'Top', '+2.2', 'dB', 59, bipolar=50), value(t, 'Low to', '250', 'Hz', 38),
                  value(t, 'Middle to', '3.5', 'kHz', 40), value(t, 'Hold', f'{hold}', '%', hold, touched == 'hold')]
    else:
        values = [value(t, 'Ceiling', f'{ceiling:.1f}', 'dB', 85, touched == 'ceiling'), value(t, 'Ahead', '3.0', 'ms', 30),
                  switch(t, 'True peak', true_peak, 'On' if true_peak else 'Off'), value(t, 'Latency', '27.7', 'ms', 0, soft=True)]
    hears = [pill(t, n, i == hear) for i, n in enumerate(['Out', 'Taken', 'Low', 'Middle', 'Top'])]
    m = meter(t, 'In', meters[0]) + meter(t, 'Out', meters[1])
    foot = 'Dim: as each band comes in. Solid: as it goes on. Dashed: its mark.' if touched != 'ride' else 'Purple: what Ride takes off each band, as it is set now.'
    open(f'project/{file}.dc.html', 'w').write(board(title, t, NAME, lanes, tabs, values, hears, hint or HELP, m, knob(t, drive, ceiling, touched == 'drive'), foot))

make('Main', 'At rest: three bands ridden, then the ceiling', DARK)
make('Ride', 'Ride held: what it takes off each band, in purple', DARK, how_far=90, touched='ride',
     hint='Ride: how far a band over its mark is brought back. At 75%, a band 12 dB over comes out 3 dB over.')
make('Hold', 'Bands, with Hold held: the balance given back', DARK, tab_on='Bands', hold=100, touched='hold',
     hint='Hold: how much of its place in the balance each band is given back. At 0 the low end leans down; at 100 it holds.')
make('Ceiling', 'Ceiling held, by true peak', DARK, tab_on='Ceiling', touched='ceiling', ceiling=-1.0,
     hint='Ceiling: nothing passes it, between the samples either, on a meter 32 times finer nor on the standard one.')
make('Taken', 'Hearing what it takes, alone', DARK, hear=1,
     hint='Taken: only what the bands and the ceiling took, at the level it went, with the music gone.')
make('Quiet', 'Nothing over its mark: nothing touched', DARK, quiet=True, meters=(-18, -14),
     hint='No band is over its mark: what comes out is what went in, to the sample, 27.7 ms late.')
make('Light', 'Light theme: the sheet turns, the glass stays', LIGHT)


# The second round, 9 December: loudness and dither, which the first
# boards left out. Three ways to show loudness (a lane, numbers by the
# meters, words alone) and two places for dither (a tab of its own, or
# the Ceiling tab), for the owner to choose.

TARGET = -14.0

def momentary_levels():
    # Loudness over each 400 ms, every 62.5 ms for four seconds: a loud
    # master around -9.6 LUFS, lifting on each kick.
    random.seed(13); out = []
    for i in range(N):
        b = i % BEAT
        out.append(-9.9 + {0: 1.7, 1: 1.3, 2: 0.7}.get(b, -0.4) + random.uniform(-0.3, 0.3))
    return out

def short_levels(moment):
    # Over the last three seconds: 48 columns, the ones before the
    # picture taken as like the first.
    hist = [sum(moment[:16]) / 16] * 48 + moment
    return [sum(hist[i + 1:i + 49]) / 48 for i in range(N)]

def loud_words(t, y, touched=None):
    held = touched == 'target'
    right = f'-9.9 integrated, {-9.9 - TARGET:.1f} over {TARGET:.0f}, range 3.8 LU'
    return (f'<text x="0" y="{y+11}" fill="{t["gink"]}" font-size="12" font-weight="500">Loudness</text>'
            f'<text x="66" y="{y+11}" fill="{t["gsoft"]}" font-size="12">-9.6 short term</text>'
            f'<text x="{W}" y="{y+11}" fill="{t["gtouch"] if held else t["gsoft"]}" font-size="12" text-anchor="end">{right}</text>')

def loud_lane(t, y, touched=None, h=30):
    # Loudness now (over 400 ms) as a thin line, over three seconds as a
    # solid one, and the target dashed: a line, not bars, so it reads as
    # a level that moves and not as one more band.
    o = [loud_words(t, y, touched)]
    top, base = y + 18, y + 18 + h
    hi, lo = -6.0, -16.0
    ypx = lambda l: top + (hi - max(lo, min(hi, l))) * h / (hi - lo)
    o.append(f'<path d="M0 {base+0.5}H{W}" stroke="{t["gline"]}" stroke-width="1"/>')
    step = W / N
    moment = momentary_levels()
    path = lambda vs: ' '.join(f'{"M" if i == 0 else "L"}{i * step + step / 2:.1f} {ypx(v):.1f}' for i, v in enumerate(vs))
    o.append(f'<path d="{path(moment)}" fill="none" stroke="{t["gsoft"]}" stroke-width="1" stroke-linejoin="round"/>')
    o.append(f'<path d="{path(short_levels(moment))}" fill="none" stroke="{t["gink"]}" stroke-width="2" stroke-linejoin="round"/>')
    mark = t['gtouch'] if touched == 'target' else t['gsoft']
    o.append(f'<path d="M0 {ypx(TARGET):.1f}H{W}" stroke="{mark}" stroke-width="{2 if touched == "target" else 1}" stroke-dasharray="3 3"/>')
    return ''.join(o)

def loud_column(t):
    return f'''<div style="display: flex; flex-direction: column; gap: 2px; width: 104px">
<div style="font-size: 12px; color: {t['gsoft']}">Short term</div>
<div style="font-size: 26px; font-weight: 500; letter-spacing: -0.03em; line-height: 1; color: {t['gink']}">-9.6<span style="font-size: 12px; color: {t['gsoft']}"> LUFS</span></div>
<div style="font-size: 12px; color: {t['gink']}; margin-top: 6px">Integrated -9.9</div>
<div style="font-size: 12px; color: {t['gsoft']}">4.1 over -14</div>
<div style="font-size: 12px; color: {t['gink']}; margin-top: 4px">Range 3.8 LU</div></div>'''

def chooser(t, name, said, touched=False):
    # The kit's menu, for a list of more than four: what is chosen, and
    # a chevron that opens the list.
    c = t['touch'] if touched else t['ink']
    return f'''<div style="display: flex; flex-direction: column; gap: 8px">
<div style="font-size: 13px; color: {t['touch'] if touched else t['soft']}">{name}</div>
<button aria-label="{name}: {said}" style="display: flex; align-items: center; gap: 8px; height: 34px; padding: 0; border: 0; background: transparent; color: {c}; font-size: 24px; font-weight: 500; letter-spacing: -0.02em; white-space: nowrap">{said}<svg aria-hidden="true" viewBox="0 0 16 16" style="width: 14px; height: 14px"><path d="M3 6l5 5 5-5" fill="none" stroke="{t['soft']}" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"/></svg></button>
<div style="height: 3px"></div></div>'''

def make2(file, title, t, loud='lane', tab_on='Ride', touched=None, hint=None, dither=None, where='finish', meters=(-3, -1)):
    hf = 0.75
    notes = {'low': 'sits 0.6 dB under where it was', 'middle': 'sits 2.3 dB over', 'top': 'sits 3.1 dB over'}
    lanes = []
    bands = [('Low', 'to 250 Hz, pushed 4.1 dB', 'low', 3), ('Middle', 'to 3.5 kHz, pulled 0.5 dB', 'middle', 5), ('Top', 'pushed 2.2 dB', 'top', 7)]
    lane_h, gap = (36, 58) if loud == 'lane' else (44, 66)
    for k, (nm, reads, kind, seed) in enumerate(bands):
        drawn, _ = lane(t, k * gap, nm, reads, notes[kind], kind, seed, hf, h=lane_h)
        lanes.append(drawn)
    held = f', dithered to {dither}' if dither else ''
    at = 2 * gap + 18 + lane_h + 6
    lanes.append(ceiling_strip(t, at, f'-1.0 dB, true peak{held}: never over', touched=touched))
    sh = 256
    if loud == 'lane':
        lanes.append(loud_lane(t, at + 50, touched))
        sh = at + 50 + 18 + 30 + 24
    elif loud == 'words':
        lanes.append(loud_words(t, at + 52, touched))
        sh = at + 52 + 34
    tabs = [tab(t, 'Ride', tab_on == 'Ride', (4, 12, 7, 10)), tab(t, 'Bands', tab_on == 'Bands', (12, 8, 5)),
            tab(t, 'Ceiling', tab_on == 'Ceiling', (3, 3, 12))]
    if where == 'finish':
        tabs.append(tab(t, 'Finish', tab_on == 'Finish', (6, 9, 12)))
    if tab_on == 'Ride':
        values = [value(t, 'Ride', '75', '%', 75), value(t, 'Round', '15', '%', 15),
                  value(t, 'Rise', '0.30', 'ms', 20), value(t, 'Fall', '120', 'ms', 45)]
    elif tab_on == 'Finish':
        values = [value(t, 'Target', f'{TARGET:.0f}', 'LUFS', 73, touched == 'target'),
                  chooser(t, 'Dither', dither or 'Off', touched == 'dither'), chooser(t, 'Shape', 'Strong'),
                  switch(t, 'Restart', False, 'Count again')]
    else:
        values = [value(t, 'Ceiling', '-1.0', 'dB', 85), value(t, 'Ahead', '3.0', 'ms', 30),
                  switch(t, 'True peak', True, 'On'), chooser(t, 'Dither', dither or 'Off', touched == 'dither'),
                  chooser(t, 'Shape', 'Strong')]
    hears = [pill(t, n, i == 0) for i, n in enumerate(['Out', 'Taken', 'Low', 'Middle', 'Top'])]
    m = meter(t, 'In', meters[0]) + meter(t, 'Out', meters[1])
    if loud == 'column':
        m = loud_column(t) + m
    foot = 'Dim: as each band comes in. Solid: as it goes on. Dashed: its mark.'
    if loud == 'lane':
        foot = 'Dim: as each band comes in. Solid: as it goes on. Dashed: its mark, or the target.'
    html = board(title, t, NAME, lanes, tabs, values, hears, hint or HELP, m, knob(t, 3.9, -1.0), foot, sh=sh)
    if loud == 'column':
        html = html.replace('gap: 14px; padding-top: 22px', 'gap: 10px; padding-top: 0px')
    open(f'project/{file}.dc.html', 'w').write(html)

TARGET_HINT = 'Target: the loudness you aim for, dashed on the loudness lane, and what integrated is told against. Drag the lane for it.'
DITHER_HINT = 'Dither: off, or to 24, 22, 20, 18 or 16 bits, last of all. The ceiling still holds, dither included.'
make2('A-Lane', 'A. Loudness as a lane under the bands', DARK)
make2('B-Column', 'B. Loudness as numbers beside the meters', DARK, loud='column')
make2('C-Words', 'C. Loudness in words alone, under the ceiling', DARK, loud='words')
make2('Finish', 'A fourth tab, Finish: Target held', DARK, tab_on='Finish', touched='target', dither='16 bits', hint=TARGET_HINT)
make2('Ceiling-Dither', 'Or no fourth tab: dither on the Ceiling tab', DARK, tab_on='Ceiling', touched='dither', dither='16 bits', where='ceiling', hint=DITHER_HINT)
make2('A-Lane-Light', 'A, light theme', LIGHT)


# 12 December: how the ceiling is held, on the face. Light or Pristine,
# for playing and for a render, each with what it costs said under it
# and its own lever under that.
def seg(t, names, on, touched=False):
    def one(i, n):
        if i == on:
            return f'<button style="height: 30px; padding: 0 12px; border: 0; border-radius: 15px; background: {t["touch"] if touched else t["ink"]}; color: {t["sheet"]}; font-size: 13px; font-weight: 500; white-space: nowrap">{n}</button>'
        return f'<button style="height: 30px; padding: 0 12px; border: 1px solid {t["pill"]}; border-radius: 15px; background: transparent; color: {t["ink"]}; font-size: 13px; font-weight: 500; white-space: nowrap">{n}</button>'
    return '<div style="display: flex; gap: 6px">' + ''.join(one(i, n) for i, n in enumerate(names)) + '</div>'

def small(t, name, said, fill=None, touched=False):
    # A lever at half size, under the choice it belongs to.
    c = t['touch'] if touched else t['ink']
    line = '' if fill is None else f'<div style="position: relative; flex: 1; height: 3px; border-radius: 2px; background: {t["track"]}"><div style="position: absolute; left: 0; width: {fill}%; height: 3px; border-radius: 2px; background: {c}"></div></div>'
    return f'<div style="display: flex; align-items: center; gap: 8px; height: 20px"><div style="font-size: 12px; color: {t["soft"]}; white-space: nowrap">{name}</div><div style="font-size: 15px; font-weight: 500; color: {c}; white-space: nowrap">{said}</div>{line}</div>'

def held(t, name, names, on, cost, lever, touched=False, news=False):
    cc = t['yellow'] if news else t['soft']
    return f"""<div style="display: flex; flex-direction: column; gap: 6px">
<div style="font-size: 13px; color: {t['touch'] if touched else t['soft']}">{name}</div>
{seg(t, names, on, touched)}
<div style="font-size: 12px; line-height: 1.25; color: {cc}">{cost}</div>
{lever}</div>"""

LIGHT_COST = 'A gain. 3 ms late, costs little.'
PRISTINE_PLAY = 'The least change that holds. 35 ms late, and heavy: half a core.'
PRISTINE_FILE = 'The least change that holds. Slow to make: half the song again.'

def make3(file, title, t, playing=0, rendering=0, touched=None, hint=None, one=None):
    notes = {'low': 'sits 0.6 dB under where it was', 'middle': 'sits 2.3 dB over', 'top': 'sits 3.1 dB over'}
    lanes = []
    for k, (nm, reads, kind, seed) in enumerate([('Low', 'to 250 Hz, pushed 4.1 dB', 'low', 3), ('Middle', 'to 3.5 kHz, pulled 0.5 dB', 'middle', 5), ('Top', 'pushed 2.2 dB', 'top', 7)]):
        drawn, _ = lane(t, k * 58, nm, reads, notes[kind], kind, seed, 0.75, h=36)
        lanes.append(drawn)
    at = 2 * 58 + 18 + 36 + 6
    how = 'Pristine' if (playing == 1 or one == 2) else 'Light'
    lanes.append(ceiling_strip(t, at, f'-1.0 dB, true peak, {how}: never over', touched='ceiling' if touched else None))
    lanes.append(loud_lane(t, at + 50, None))
    sh = at + 50 + 18 + 30 + 24
    tabs = [tab(t, 'Ride', False, (4, 12, 7, 10)), tab(t, 'Bands', False, (12, 8, 5)), tab(t, 'Ceiling', True, (3, 3, 12)), tab(t, 'Finish', False, (6, 9, 12))]
    ahead = small(t, 'Ahead', '3.0 ms', 30)
    tones = small(t, 'Spare tones', '18 dB', 100, touched == 'tones')
    if one is None:
        play = held(t, 'Playing', ['Light', 'Pristine'], playing, PRISTINE_PLAY if playing else LIGHT_COST,
                    tones if playing else ahead, touched == 'playing')
        # rendering: 0 Pristine, 1 As playing
        differs = rendering == 0 and playing == 0
        file_cost = PRISTINE_FILE if rendering == 0 and playing == 0 else ('The file is what you hear.' if rendering == 1 or playing == 1 else PRISTINE_FILE)
        ren = held(t, 'Rendering', ['Pristine', 'As playing'], 1 if playing == 1 and rendering == 1 else rendering, file_cost,
                   tones if differs else '<div style="height: 20px"></div>', touched == 'rendering')
        cols = '1.25fr 1.45fr 0.9fr 0.9fr'
        values = [play, ren, value(t, 'Ceiling', '-1.0', 'dB', 85), switch(t, 'True peak', True, 'On')]
        news = 'The file will be Pristine, which is not what you are hearing. Play it Pristine to hear it first.' if differs else None
    else:
        costs = [LIGHT_COST + ' The file is what you hear.',
                 'You hear Light. The file is Pristine: the least change that holds, slow to make, and not what you heard.',
                 PRISTINE_PLAY + ' The file is what you hear.']
        block = f"""<div style="display: flex; flex-direction: column; gap: 6px">
<div style="font-size: 13px; color: {t['touch'] if touched else t['soft']}">Hold</div>
{seg(t, ['Light', 'Light, Pristine file', 'Pristine'], one, bool(touched))}
<div style="font-size: 12px; line-height: 1.25; color: {t['yellow'] if one == 1 else t['soft']}">{costs[one]}</div>
<div style="display: flex; gap: 22px">{ahead if one < 2 else ''}{tones if one > 0 else ''}</div></div>"""
        cols = '2.9fr 0.9fr 0.9fr'
        values = [block, value(t, 'Ceiling', '-1.0', 'dB', 85), switch(t, 'True peak', True, 'On')]
        news = None
    hears = [pill(t, n, i == 0) for i, n in enumerate(['Out', 'Taken', 'Low', 'Middle', 'Top'])]
    m = meter(t, 'In', -3) + meter(t, 'Out', -1)
    foot = 'Dim: as each band comes in. Solid: as it goes on. Dashed: its mark, or the target.'
    html = board(title, t, NAME, lanes, tabs, values, hears, hint or HELP, m, knob(t, 3.9, -1.0), foot, sh=sh)
    html = html.replace(f'grid-template-columns: repeat({len(values)}, minmax(0, 1fr))', f'grid-template-columns: {cols}')
    html = html.replace('flex-grow: 1; align-items: center">', 'flex-grow: 1; align-items: start; padding-top: 4px">', 1)
    if news:
        html = html.replace(f'color: {t["soft"]}; line-height: 1.35; margin-left: 10px">{hint or HELP}', f'color: {t["yellow"]}; line-height: 1.35; margin-left: 10px">{news}')
    open(f'project/{file}.dc.html', 'w').write(html)

PLAY_HINT = 'Playing: how the ceiling is held while you listen. Pristine is 35 ms late and takes about half a processor core.'
TONE_HINT = 'Spare tones: how much less a voice or a held note is taken to hide than a drum as loud. 0 is by loudness alone.'
make3('Hold-Two', 'A. Two choices: as it starts, Light to play, Pristine to a file', DARK)
make3('Hold-Two-Pristine', 'A. Pristine held for playing: its cost, and its lever under it', DARK, playing=1, rendering=1, touched='playing', hint=PLAY_HINT)
make3('Hold-Two-Same', 'A. Light for both: the file is what you hear', DARK, playing=0, rendering=1)
make3('Hold-One', 'B. One choice of three, Light chosen', DARK, one=0)
make3('Hold-One-File', 'B. The middle one: Light to play, Pristine to a file', DARK, one=1)
make3('Hold-One-Pristine', 'B. Pristine, Spare tones held', DARK, one=2, touched='tones', hint=TONE_HINT)
make3('Hold-Two-Light', 'A, light theme', LIGHT)


# 13 December: four notches, not two names. Light is the gain; the other
# three are the least change at a tenth, a third and all of its work.
NOTCHES = ['Light', 'Fair', 'Fine', 'Pristine']
PLAY_COST = ['A gain. 3 ms late, costs little.',
             'The least change, a tenth of its work. 35 ms late, light.',
             'The least change, a third of its work. 35 ms late, a sixth of a core.',
             'The least change, all of it. 35 ms late, and heavy: half a core.']
FILE_COST = ['A gain. Made as fast as it plays.',
             'The least change, a tenth of its work. Quick to make.',
             'The least change, a third of its work. A sixth of the song to make.',
             'The least change, all of it. Slow to make: half the song again.']

def notched(t, at, touched=False, w=216, dim=False):
    # A line with a notch for each way, the names under it, and the
    # one chosen filled.
    c = t['touch'] if touched else (t['soft'] if dim else t['ink'])
    step = (w - 12) / (len(NOTCHES) - 1)
    o = [f'<svg viewBox="0 0 {w} 40" style="width: {w}px; height: 40px; display: block">',
         f'<path d="M6 10H{w - 6}" stroke="{t["track"]}" stroke-width="3" stroke-linecap="round"/>',
         f'<path d="M6 10H{6 + at * step:.1f}" stroke="{c}" stroke-width="3" stroke-linecap="round"/>']
    for i, n in enumerate(NOTCHES):
        x = 6 + i * step
        on = i == at
        o.append(f'<circle cx="{x:.1f}" cy="10" r="{7 if on else 3.5}" fill="{c if on or i < at else t["pill"]}"/>')
        anchor = 'start' if i == 0 else ('end' if i == len(NOTCHES) - 1 else 'middle')
        tx = 0 if i == 0 else (w if i == len(NOTCHES) - 1 else x)
        o.append(f'<text x="{tx:.1f}" y="34" text-anchor="{anchor}" font-size="12" font-weight="{500 if on else 400}" fill="{c if on else t["soft"]}">{n}</text>')
    return ''.join(o) + '</svg>'

def way(t, name, at, cost, lever, touched=False, news=False, dim=False, w=216):
    return f"""<div style="display: flex; flex-direction: column; gap: 2px; width: {w}px">
<div style="font-size: 13px; color: {t['touch'] if touched else t['soft']}">{name}</div>
{notched(t, at, touched, w, dim)}
<div style="font-size: 12px; line-height: 1.2; min-height: 29px; color: {t['yellow'] if news else t['soft']}">{cost}</div>
{lever}</div>"""

def link(t, on):
    return f"""<div style="display: flex; flex-direction: column; align-items: center; gap: 4px; padding-top: 22px; width: 34px">
<svg viewBox="0 0 34 34" style="width: 34px; height: 34px"><circle cx="17" cy="17" r="16" fill="{t['ink'] if on else 'none'}" stroke="{t['pill']}"/>
<path d="M11 17h12M9 12a5 5 0 0 0 0 10M25 12a5 5 0 0 1 0 10" stroke="{t['sheet'] if on else t['ink']}" stroke-width="2" fill="none" stroke-linecap="round"/></svg></div>"""

def dial(t, at, touched=False):
    # A dial of four stops.
    c = t['touch'] if touched else t['ink']
    o = ['<svg viewBox="0 0 120 96" style="width: 120px; height: 96px">']
    for i in range(4):
        a = math.radians(-135 + i * 90)
        x, y = 60 + 44 * math.sin(a), 52 - 44 * math.cos(a)
        o.append(f'<circle cx="{x:.1f}" cy="{y:.1f}" r="{4.5 if i == at else 3}" fill="{c if i <= at else t["pill"]}"/>')
    a = math.radians(-135 + at * 90)
    o.append(f'<circle cx="60" cy="52" r="30" fill="{t["track"]}"/>')
    o.append(f'<path d="M60 52L{60 + 26 * math.sin(a):.1f} {52 - 26 * math.cos(a):.1f}" stroke="{c}" stroke-width="4" stroke-linecap="round"/>')
    return ''.join(o) + '</svg>'

def make4(file, title, t, playing=0, rendering=0, linked=True, form='two', which='playing', touched=None, hint=None):
    notes = {'low': 'sits 0.6 dB under where it was', 'middle': 'sits 2.3 dB over', 'top': 'sits 3.1 dB over'}
    lanes = []
    for k, (nm, reads, kind, seed) in enumerate([('Low', 'to 250 Hz, pushed 4.1 dB', 'low', 3), ('Middle', 'to 3.5 kHz, pulled 0.5 dB', 'middle', 5), ('Top', 'pushed 2.2 dB', 'top', 7)]):
        drawn, _ = lane(t, k * 58, nm, reads, notes[kind], kind, seed, 0.75, h=36)
        lanes.append(drawn)
    at = 2 * 58 + 18 + 36 + 6
    rendering = playing if linked else rendering
    differs = rendering != playing
    # The line on the picture says both, whatever tab is open.
    both = f'playing {NOTCHES[playing]}, file {NOTCHES[rendering]}'
    strip = ceiling_strip(t, at, f'-1.0 dB, true peak: {both}', touched='ceiling' if touched else None)
    if differs:
        strip = strip.replace(f'file {NOTCHES[rendering]}</text>', f'<tspan fill="{t["yellow"]}">file {NOTCHES[rendering]}</tspan></text>')
    lanes.append(strip)
    lanes.append(loud_lane(t, at + 50, None))
    sh = at + 50 + 18 + 30 + 24
    tabs = [tab(t, 'Ride', False, (4, 12, 7, 10)), tab(t, 'Bands', False, (12, 8, 5)), tab(t, 'Ceiling', True, (3, 3, 12)), tab(t, 'Finish', False, (6, 9, 12))]
    ahead = small(t, 'Ahead', '3.0 ms', 30)
    tones = small(t, 'Spare tones', '18 dB', 100, touched == 'tones')
    blank = '<div style="height: 20px"></div>'
    lever = lambda n: ahead if n == 0 else tones
    if form == 'two':
        play = way(t, 'Playing', playing, PLAY_COST[playing], lever(playing), touched == 'playing')
        ren = way(t, 'Rendering', rendering, 'The file is what you hear.' if linked else FILE_COST[rendering],
                  blank if linked or (rendering == 0) == (playing == 0) else lever(rendering), touched == 'rendering', dim=linked)
        cols = '216px 34px 216px 1fr 1fr'
        values = [play, link(t, linked), ren, value(t, 'Ceiling', '-1.0', 'dB', 85), switch(t, 'True peak', True, 'On')]
    else:
        n = playing if which == 'playing' else rendering
        cost = (PLAY_COST if which == 'playing' else FILE_COST)[n]
        pick = f"""<div style="display: flex; flex-direction: column; gap: 8px; padding-top: 2px">
<div style="font-size: 13px; color: {t['soft']}">Set for</div>
{seg(t, ['Playing', 'Rendering'], 0 if which == 'playing' else 1)}
<div style="font-size: 12px; line-height: 1.3; color: {t['soft']}">Playing <span style="color: {t['ink']}; font-weight: 500">{NOTCHES[playing]}</span><br>File <span style="color: {t['yellow'] if differs else t['ink']}; font-weight: 500">{NOTCHES[rendering]}</span></div></div>"""
        turn = f"""<div style="display: flex; gap: 10px; align-items: flex-start">{dial(t, n, bool(touched))}
<div style="display: flex; flex-direction: column; gap: 5px; padding-top: 2px">
<div style="font-size: 26px; font-weight: 500; letter-spacing: -0.03em; line-height: 1; color: {t['touch'] if touched else t['ink']}">{NOTCHES[n]}</div>
<div style="font-size: 12px; line-height: 1.25; color: {t['soft']}; max-width: 190px">{cost}</div>
{lever(n)}</div></div>"""
        cols = '170px 1fr 0.5fr 0.5fr'
        values = [pick, turn, value(t, 'Ceiling', '-1.0', 'dB', 85), switch(t, 'True peak', True, 'On')]
    how = 'Link the two, or play' if form == 'two' else 'Play'
    news = f'The file will be {NOTCHES[rendering]}, which is not what you are hearing. {how} it {NOTCHES[rendering]} to hear it first.' if differs else None
    hears = [pill(t, n, i == 0) for i, n in enumerate(['Out', 'Taken', 'Low', 'Middle', 'Top'])]
    m = meter(t, 'In', -3) + meter(t, 'Out', -1)
    foot = 'Dim: as each band comes in. Solid: as it goes on. Dashed: its mark, or the target.'
    html = board(title, t, NAME, lanes, tabs, values, hears, hint or HELP, m, knob(t, 3.9, -1.0), foot, sh=sh)
    html = html.replace(f'grid-template-columns: repeat({len(values)}, minmax(0, 1fr))', f'grid-template-columns: {cols}')
    html = html.replace('flex-grow: 1; align-items: center">', 'flex-grow: 1; align-items: start; padding-top: 4px">', 1)
    if news:
        html = html.replace(f'color: {t["soft"]}; line-height: 1.35; margin-left: 10px">{hint or HELP}', f'color: {t["yellow"]}; line-height: 1.35; margin-left: 10px">{news}')
    open(f'project/{file}.dc.html', 'w').write(html)

FINE_HINT = 'Fine: the least change at a third of its work. Most of the punch and half of the clean sides, for a sixth of a core.'
make4('Notch-Two', 'C. Both at once: two notched lines, linked, as it starts', DARK)
make4('Notch-Two-Fine', 'C. Playing held at Fine: the file follows, linked', DARK, playing=2, touched='playing', hint=FINE_HINT)
make4('Notch-Two-Apart', 'C. Unlinked: Fair to play, Pristine to a file', DARK, playing=1, rendering=3, linked=False)
make4('Notch-Two-Light', 'C, light theme', LIGHT, playing=1, rendering=3, linked=False)
make4('Notch-Pill', 'D. One dial and a pill: Playing chosen, both said beside it', DARK, playing=1, rendering=3, linked=False, form='pill', which='playing')
make4('Notch-Pill-File', 'D. The pill at Rendering: the dial now sets the file', DARK, playing=1, rendering=3, linked=False, form='pill', which='rendering', touched='dial')

boards = [("Main", "At rest: three bands ridden, then the ceiling"), ("Ride", "Ride held: purple for what it takes"),
          ("Hold", "Bands tab, Hold held: the balance given back"), ("Ceiling", "Ceiling held, by true peak"),
          ("Taken", "Hear what it takes, alone"), ("Quiet", "Nothing over its mark"), ("Light", "Light theme")]
second = [("A-Lane", "A. Loudness as a lane under the bands"), ("B-Column", "B. Loudness as numbers beside the meters"),
          ("C-Words", "C. Loudness in words alone, under the ceiling"), ("Finish", "A fourth tab, Finish, with Target held"),
          ("Ceiling-Dither", "Or no fourth tab: dither on the Ceiling tab"), ("A-Lane-Light", "A, light theme")]
third = [("Hold-Two", "A. Two choices: as it starts, Light to play, Pristine to a file"),
         ("Hold-Two-Pristine", "A. Pristine held for playing: its cost, and its lever under it"),
         ("Hold-Two-Same", "A. Light for both: the file is what you hear"), ("Hold-Two-Light", "A, light theme"),
         ("Hold-One", "B. One choice of three, Light chosen"), ("Hold-One-File", "B. The middle one: Light to play, Pristine to a file"),
         ("Hold-One-Pristine", "B. Pristine, Spare tones held")]
fourth = [("Notch-Two", "C. Both at once: two notched lines, linked, as it starts"),
          ("Notch-Two-Fine", "C. Playing held at Fine: the file follows, linked"),
          ("Notch-Two-Apart", "C. Unlinked: Fair to play, Pristine to a file"), ("Notch-Two-Light", "C, light theme"),
          ("Notch-Pill", "D. One dial and a pill: Playing chosen, both said beside it"),
          ("Notch-Pill-File", "D. The pill at Rendering: the dial now sets the file")]
canvas = {"v": 3, "createdOnFiles": {"v": 1, "at": "2026-12-09T05:20:00Z"}, "title": "Brimful: bands ridden into a ceiling that holds",
  "launch": {"view": "canvas"}, "pages": [],
  "boards": {**{f"{n}.dc.html": {"x": (i % 4) * 940, "y": (i // 4) * 740, "w": 860, "h": 600, "title": ti, "radius": 24} for i, (n, ti) in enumerate(boards)},
             **{f"{n}.dc.html": {"x": (i % 4) * 940, "y": 2700 + (i // 4) * 740, "w": 860, "h": 600, "title": ti, "radius": 24} for i, (n, ti) in enumerate(second)},
             **{f"{n}.dc.html": {"x": (i % 4) * 940, "y": 5400 + (i // 4) * 740, "w": 860, "h": 600, "title": ti, "radius": 24} for i, (n, ti) in enumerate(third)},
             **{f"{n}.dc.html": {"x": (i % 4) * 940, "y": 8100 + (i // 4) * 740, "w": 860, "h": 600, "title": ti, "radius": 24} for i, (n, ti) in enumerate(fourth)}},
  "order": [f"{n}.dc.html" for n, _ in boards] + [f"{n}.dc.html" for n, _ in second] + [f"{n}.dc.html" for n, _ in third] + [f"{n}.dc.html" for n, _ in fourth],
  "notes": {
    "head": {"x": 0, "y": -300, "text": "Brimful: bands ridden into a ceiling that holds", "kind": "title1", "maxW": 3680},
    "n1": {"x": 0, "y": 1480, "w": 560, "text": "What you heard as better than your chain, made a plugin. The sound is cut where Kraftur cuts it, at 250 Hz and 3.5 kHz, with no turn of phase; each band has a gain that rides it towards a mark of its own, set by the push you gave each band in Kraftur; then a ceiling that looks 3 ms ahead and holds by true peak. The picture is the three bands over the last four seconds, each as it comes in and as it goes on, with its mark, and under them what the ceiling took. Each band says where it now sits in the balance, which is what you heard move."},
    "n2": {"x": 640, "y": 1480, "w": 560, "text": "The settings. Level, the kit's one knob: In is the drive into it, Out the ceiling, and linked they move as one, so pushing harder plays at the same loudness to compare. Ride is how far a band is brought back (75% is what you heard); Round is how much goes round the bands untouched (15%, Kraftur's dry); Rise and Fall the bands' speeds. Bands: each band's push, and Hold, how much of the balance it is given back, from your lean to none. Ceiling: the ceiling, how far it looks ahead, true peak, and the latency it costs. Hear plays the result, what was taken alone, or one band."},
    "n3": {"x": 1280, "y": 1480, "w": 560, "text": "Decided by the owner, 9 December 2026: the name is Brimful; Hold stays; the borders are set on the Bands tab, beside each band's push. Still to come: loudness (momentary, short, whole) and loudness range, and dither, drawn below on 9 December for you to choose."},
    "head2": {"x": 0, "y": 2400, "text": "Loudness and dither: three ways to show loudness, two places for dither", "kind": "title1", "maxW": 3680},
    "n4": {"x": 0, "y": 4180, "w": 560, "text": "Three ways to show loudness. A, a lane under the ceiling: loudness now as a thin line and over three seconds as a solid one, across the same four seconds as the bands, your target dashed, and in words the short term, the integrated against the target, and the range. Pro-L 2 and Limitless both draw loudness over time; neither draws it beside what each band is doing. B, numbers beside the meters: the picture as it is, with short term large and integrated and range under it. C, words alone: A's line of words under the ceiling, with no lane."},
    "n5": {"x": 640, "y": 4180, "w": 560, "text": "Two places for the settings. A fourth tab, Finish: Target, Dither (off, or 24, 22, 20, 18 or 16 bits, as Pro-L 2 offers), Shape (Flat, Gentle or Strong: how far the hiss is moved to where the ear hears least, worked out for the rate the session runs at) and Restart. Or no fourth tab: Dither and Shape join the Ceiling tab, and the target is set by dragging across the loudness on the picture. Either way the ceiling still holds with dither on, dither included, and its line says it is dithered. Dither stops on digital silence. Integrated counts from when the host starts playing, or from Restart."},
    "head3": {"x": 0, "y": 5100, "text": "How the ceiling is held, on the face: Light or Pristine, for playing and for a file", "kind": "title1", "maxW": 3680},
    "n7": {"x": 0, "y": 6900, "w": 560, "text": "Why. Since 0.1.6 a render at Best has held the ceiling a different way from playing, and since 0.1.7 that way can be played, both from Settings. You ranked it first and then said it is too notable a difference to sit opaquely behind a render: on a mastering chain what is chosen must be plain. So the two ways are named for what they are and what they cost, on the Ceiling tab. Light: the ceiling as a gain, 3 ms late, costs little. Pristine: the least change that holds, 35 ms late while playing and about half a processor core, slow to make as a file. Each choice says its cost under it, and its own lever under that: Ahead for Light, Spare tones for Pristine (how much less a voice is taken to hide than a drum as loud, 0 to 18 dB, 18 where it starts, which is the weighing you preferred on the drums blind)."},
    "n8": {"x": 640, "y": 6900, "w": 560, "text": "A, two choices side by side. Playing: Light or Pristine. Rendering: Pristine or As playing. These are the two settings Brimful already has, moved from Settings to the face and renamed, so no session breaks. When the file will not be what you hear, the foot of the sheet says so in yellow, which is the one colour kept for news. B, one choice of three: Light; Light with a Pristine file; Pristine. One control, every state named, but the middle name is long and the two things it sets are folded into one. Either way the ceiling's line on the picture says Light or Pristine. Both remove When playing and When rendering from Brimful's Settings, since they are on the face."},
    "n9": {"x": 1280, "y": 6900, "w": 560, "text": "For you to choose. One: A or B. Two: where a new Brimful starts. As drawn it starts as 0.1.7 does, Light to play and Pristine to a file, with the yellow line saying the file differs; the other way is Light for both, so nothing is ever exported that was not heard unless Pristine is asked for by name. Three: the words. Pristine is yours; Spare tones is mine and can be anything plain. Four: whether Pristine should also offer a lighter middle, fewer steps for less cost, which the figures say keeps two thirds of the punch and a third of the clean sides."},
    "head4": {"x": 0, "y": 7800, "text": "Four notches, for playing and for a file: both at once, or one dial and a pill", "kind": "title1", "maxW": 3680},
    "n10": {"x": 0, "y": 9600, "w": 560, "text": "From you, 13 December: a lighter middle is wanted, which makes the choice a notched line or dial, set for playing and for rendering; if both cannot fit, a Playing | Rendering pill and a top-level sign of both. This replaces A and B above. Four notches. Light: the gain. Fair, Fine, Pristine: the least change at a tenth, a third and all of its work. By the figures on your minute Fine keeps nine tenths of the strikes' edge and half of what makes the sides clean for a third of the cost; Fair keeps two thirds and a third for a tenth. The names Fair and Fine are mine. None of the three has been heard against the others."},
    "n11": {"x": 640, "y": 9600, "w": 560, "text": "C, both at once. They do fit: two notched lines on the Ceiling tab, Playing and Rendering, each with what it costs under it and its lever under that (Ahead for Light, Spare tones for the rest). Between them the kit's link, as on the Level knob: linked, the file is what you hear, and the Rendering line greys and follows. Unlinked, the file can be finer than what you play, and the foot says so in yellow. D, one dial and a pill: the pill chooses which the dial sets, and both are always said beside it. Either way the ceiling's line on the picture says both, whatever tab is open, the file's in yellow when it is not what you hear."},
    "n12": {"x": 1280, "y": 9600, "w": 560, "text": "For you to choose. One: C or D. C shows both without a click and costs a narrower Ceiling and True peak; D is roomier and hides one of the two behind the pill. Two: where a new Brimful starts. Drawn linked at Light, so nothing is exported that was not heard; the other way is unlinked with the file at Pristine, as 0.1.7 does. Three: the words Fair, Fine, Pristine and Spare tones. Four: whether three depths are one too many, and Light, Fine, Pristine would do."},
    "n13": {"x": 1920, "y": 9600, "w": 560, "text": "Decided by the owner, 13 December 2026: C, both at once; a new Brimful linked, at Light; the words Light, Fair, Fine and Pristine, and Spare tones; three depths of the least change kept. Built in Brimful 0.1.8. Two things differ from the boards. The cost under each line is measured and said as a multiple of Light's, 3, 5 and 13 times, where the boards guessed at shares of a core. And the news that a file will not be what is heard stands in yellow under the Rendering line and in the ceiling's words on the picture, not at the foot, which stays the hint's."},
    "n6": {"x": 1280, "y": 4180, "w": 560, "text": "Decided by the owner, 9 December 2026: A, loudness as a lane under the ceiling, and the Finish tab for Target, Dither, Shape and Restart. Built in Brimful 0.1.3, with the window a little larger so the bands keep their room."}},
  "designSystems": []}
json.dump(canvas, open('project/canvas.json', 'w'))
print('made', sorted(os.listdir('project')))
