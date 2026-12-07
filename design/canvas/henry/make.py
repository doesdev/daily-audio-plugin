import math, json, os
OUT=os.path.join(os.path.dirname(os.path.abspath(__file__)), 'project')
W,H=860,600
DARK=dict(ground='#0B0B0D',glass='#17171A',gedge='1px solid #25252A',sheet='#28282D',ink='#F4F4F6',soft='#A3A3AE',track='#3D3D45',edge='#4A4A53',touch='#B3A1FF',shadow='0 -12px 30px -10px rgba(0,0,0,0.7), 0 0 0 1px #34343B',on='#151518')
LIGHT=dict(ground='#D9D9DE',glass='#151518',gedge='0',sheet='#F6F6F8',ink='#151518',soft='#5B5B66',track='#DADAE0',edge='#C9C9D0',touch='#6142D6',shadow='0 -10px 30px -12px rgba(0,0,0,0.45)',on='#F6F6F8')
G=dict(ink='#F4F4F6',soft='#9494A0',line='#2A2A30',touch='#B3A1FF',track='#34343B',pill='#232328')
def bell(hz,gain,q,at):
    x=at/hz; r=10**(gain/40); p=lambda b:(1-x*x)**2+(b*x)**2
    return 10*math.log10(p(r/q)/p(1/(r*q)))
def shelf(hz,gain,at):
    x=at/hz; r=10**(gain/40); s=math.sqrt(r)/0.7071
    p=lambda c:(c[0]-c[2]*x*x)**2+(c[1]*x)**2
    return 10*math.log10(r*r*p([r,s,1])/p([1,s,r]))
REST,LIFT,Q,UP=450,14,5,8
def two(at,q,hz): return bell(at,LIFT,q,hz)+bell(2*at,UP,q,hz)
TOE=REST*(1/0.15)**0.5
PW,PH=560,200
LO,SPANX=80,64
def fx(hz): return PW*math.log(hz/LO)/math.log(SPANX)
def path(fn,span=18):
    pts=[]
    for i in range(0,PW+1,2):
        hz=LO*SPANX**(i/PW); y=PH*0.62-fn(hz)*(PH*0.58)/span
        pts.append(f"{'L' if pts else 'M'}{i} {y:.1f}")
    return ''.join(pts)
def picture(full,held=False,aria=''):
    # full: how far along its sweep the peak is, 0 at rest to 1 at the toe.
    acc=G['touch'] if held else G['ink']
    at=REST*(TOE/REST)**full
    wide=Q/(1+0.9*full)
    y0=PH*0.62
    s=[f'<svg role="img" aria-label="{aria}" viewBox="0 0 {PW} {PH+46}" style="width: {PW}px; height: {PH+46}px; flex-shrink: 0">']
    s.append(f'<path d="M0 {y0}H{PW}" stroke="{G["track"]}" stroke-width="1"/>')
    for hz,t in ((100,'100 Hz'),(1000,'1 kHz'),(4000,'4 kHz')):
        s.append(f'<text x="{fx(hz)+4:.0f}" y="{PH-4}" fill="{G["soft"]}" font-size="11">{t}</text>')
    # how far it can go: from where it rests to where a full core leaves it
    for k in (1,2):
        s.append(f'<rect x="{fx(k*REST):.1f}" y="{y0-3}" width="{fx(TOE)-fx(REST):.1f}" height="6" rx="3" fill="{G["track"]}"/>')
    s.append(f'<text x="{fx(REST):.1f}" y="{y0+20}" fill="{G["soft"]}" font-size="11" text-anchor="middle">at rest</text>')
    s.append(f'<text x="{fx(TOE):.1f}" y="{y0+20}" fill="{G["soft"]}" font-size="11" text-anchor="middle">core full</text>')
    # where it has just been, fainter the longer ago
    if full>0.05:
        for k,op in ((0.25,0.12),(0.5,0.2),(0.75,0.3)):
            f=full*k; a=REST*(TOE/REST)**f
            s.append(f'<path d="{path(lambda hz: two(a,Q/(1+0.9*f),hz))}" fill="none" stroke="{acc}" stroke-opacity="{op}" stroke-width="1.5"/>')
        s.append(f'<path d="{path(lambda hz: two(REST,Q,hz))}" fill="none" stroke="{G["soft"]}" stroke-width="1.5" stroke-dasharray="2 6" stroke-linecap="round"/>')
    s.append(f'<path d="{path(lambda hz: two(at,wide,hz))}" fill="none" stroke="{acc}" stroke-width="2.25" stroke-linejoin="round"/>')
    s.append(f'<circle cx="{fx(at):.1f}" cy="{y0}" r="6" fill="{acc}" stroke="#17171A" stroke-width="3"/>')
    s.append(f'<circle cx="{fx(2*at):.1f}" cy="{y0}" r="4.5" fill="{acc}" stroke="#17171A" stroke-width="3"/>')
    # the core, as one bar
    by=PH+22
    s.append(f'<rect x="0" y="{by}" width="{PW}" height="14" rx="7" fill="{G["track"]}"/>')
    if full>0.02: s.append(f'<rect x="0" y="{by}" width="{PW*full:.0f}" height="14" rx="7" fill="{acc}"/>')
    said='The core: nearly empty. The peaks are where they rest' if full<0.05 else f'The core: {round(full*100)}% full. The peaks are at {round(at/10)*10} and {round(at/5)*10} Hz'
    s.append(f'<text x="{PW}" y="{by-8}" fill="{acc if held else G["soft"]}" font-size="12" font-weight="500" text-anchor="end">{said}</text>')
    s.append('</svg>')
    return ''.join(s)
def value(T,name,text,unit,fill,touched=False):
    ink=T['touch'] if touched else T['ink']; lab=T['touch'] if touched else T['soft']
    return f'''<div style="display: flex; flex-direction: column; gap: 8px">
<div style="font-size: 13px; color: {lab}; font-weight: {600 if touched else 400}">{name}</div>
<div style="font-size: 34px; font-weight: 500; letter-spacing: -0.04em; line-height: 1; color: {ink}; white-space: nowrap">{text}<span style="font-size: 13px; letter-spacing: 0"> {unit}</span></div>
<div style="position: relative; height: 3px; border-radius: 2px; background: {T['track']}"><div style="position: absolute; left: 0; width: {fill}; height: 3px; border-radius: 2px; background: {ink}"></div></div>
</div>'''
def tab(T,name,on):
    return f'<button role="tab" aria-selected="{"true" if on else "false"}" style="flex: 1 1 0; height: 44px; padding: 0 0 8px; border: 0; border-bottom: 3px solid {T["ink"] if on else T["track"]}; background: transparent; color: {T["ink"] if on else T["soft"]}; font-size: 15px; font-weight: 500; text-align: left">{name}</button>'
def pill(T,t,on=False):
    return f'<button style="height: 44px; padding: 0 18px; border: {"0" if on else "1px solid "+T["edge"]}; border-radius: 22px; background: {T["ink"] if on else "transparent"}; color: {T["on"] if on else T["ink"]}; font-size: 13px; font-weight: 500; white-space: nowrap">{t}</button>'
def board(T,title,full=0.0,held=False):
    aria='Two peaks an octave apart, where they rest' if full<0.05 else 'Both peaks swept up from where they rest by the note itself, with where they have just been, and the core under them as one bar'
    loud=full>0.05
    meters=f'''<div style="display: flex; flex-direction: column; justify-content: flex-end; gap: 14px; flex-grow: 1">
<div><div style="font-size: 12px; color: {G['soft']}">In</div><div style="font-size: 26px; font-weight: 500; letter-spacing: -0.03em">{"-6" if loud else "-30"}<span style="font-size: 12px; color: {G['soft']}"> dB</span></div></div>
<div><div style="font-size: 12px; color: {G['soft']}">Out</div><div style="font-size: 26px; font-weight: 500; letter-spacing: -0.03em">{"-4" if loud else "-27"}<span style="font-size: 12px; color: {G['soft']}"> dB</span></div></div>
</div>'''
    glass=f'''<div style="display: flex; align-items: center; gap: 12px; height: 44px">
<div style="font-size: 26px; font-weight: 600; letter-spacing: -0.03em; font-style: italic">DAP</div>
<div style="font-size: 14px; font-weight: 500">Henry</div>
<div style="font-size: 13px; color: {G['soft']}">a wah the note itself sweeps</div>
</div>
<div style="display: flex; gap: 24px; flex-grow: 1">{meters}{picture(full,held,aria)}</div>'''
    vals=[value(T,'Rests at','450','Hz','45%'),value(T,'Peak','14.0','dB','78%'),value(T,'Upper','8.0','dB','44%'),value(T,'Width','5.0','Q','55%'),value(T,'Drive','70','%','70%',held),value(T,'Mix','100','%','100%')]
    foot=('<span style="color: '+T['ink']+'; font-weight: 600">Drive</span> How hard the note is pushed into the coil. The harder, the sooner the core fills and the further both peaks are swept up. There is no follower: the iron is what follows.') if held else 'Drag a number to change it. Shift for fine. Double-click it to type one, or its line for the default.'
    sheet=f'''<div style="display: grid; grid-template-columns: repeat({len(vals)}, minmax(0, 1fr)); gap: 18px; flex-grow: 1; align-items: center">{''.join(vals)}</div>
<div style="display: flex; align-items: center; gap: 12px; min-height: 44px">{pill(T,'Coil')}<div style="flex-grow: 1; font-size: 12px; color: {T['soft']}; line-height: 1.4">{foot}</div></div>'''
    top=344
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
<div style="width: {W}px; height: {H}px; box-sizing: border-box; background: {T['ground']}; font-family: 'Bricolage Grotesque', sans-serif; color: {T['ink']}; position: relative; overflow: hidden">
<div style="position: absolute; left: 18px; top: 18px; width: {W-36}px; height: 394px; box-sizing: border-box; border-radius: 28px; background: {T['glass']}; border: {T['gedge']}; color: {G['ink']}; padding: 16px 26px 76px; display: flex; flex-direction: column; gap: 6px">
{glass}
</div>
<div style="position: absolute; left: 44px; top: {top}px; width: {W-88}px; height: {H-top-20}px; box-sizing: border-box; border-radius: 26px; background: {T['sheet']}; padding: 14px 26px 16px; display: flex; flex-direction: column; gap: 10px; box-shadow: {T['shadow']}">
{sheet}
</div>
</div>
</x-dc>
<script type="text/x-dc" data-dc-script data-props='{{"$preview":{{"width":{W},"height":{H}}}}}'>
class Component extends DCLogic {{
renderVals() {{
return {{}};
}}
}}
</script>
</body>
</html>
'''
boards=[('Main.dc.html','Played quietly: the peaks where they rest',board(DARK,'Henry, played quietly')),
 ('Loud.dc.html','A loud note: the core fills and both peaks are swept up',board(DARK,'Henry on a loud note',full=0.7)),
 ('Held.dc.html','Drive held: purple for what it shapes',board(DARK,'Henry with Drive held',full=0.7,held=True)),
 ('Light.dc.html','Light theme',board(LIGHT,'Henry, light theme',full=0.45))]
bd={}; order=[]
for i,(f,t,html) in enumerate(boards):
    open(os.path.join(OUT,f),'w').write(html)
    bd[f]=dict(x=(i%3)*(W+80),y=(i//3)*(H+140),w=W,h=H,title=t,radius=24); order.append(f)
notes={'head':dict(x=0,y=-300,text='Henry: a wah the note itself sweeps',kind='title1',maxW=3*W+160),
 'n1':dict(x=0,y=2*(H+140),w=540,text='A wah is a narrow peak made by a coil, swept by a foot or by a follower. Here there are two, an octave apart on one core, and nothing sweeps them but the note: a loud note fills the core, the inductance falls, and both go up together, coming back as the note dies. The iron is the follower.'),
 'n2':dict(x=620,y=2*(H+140),w=540,text='The picture only this plugin has: the peaks where they rest, dotted; where they are now; where they have just been, fainter; the stretch each can cover, from at rest to core full, which the iron sets and is about an octave and a third; and the core as one bar.'),
 'n3':dict(x=1240,y=2*(H+140),w=540,text='Decided on 6 December: the name is Henry; it sweeps up only, as the iron does; and there are two peaks, the second an octave over the first. Upper is how tall the second is, and at nothing there is one peak. Input and output are on the one knob by the meters, as in every plugin, so Output is not on the sheet.')}
idx=dict(v=3,createdOnFiles=dict(v=1,at='2026-12-05T07:00:00Z'),title='Henry: a wah the note itself sweeps',launch=dict(view='canvas'),pages=[],boards=bd,order=order,notes=notes,designSystems=[])
json.dump(idx,open(os.path.join(OUT,'canvas.json'),'w'))
print('ok')
