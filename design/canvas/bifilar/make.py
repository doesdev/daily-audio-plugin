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
# The two bands: name, shape, pitch, gain, width. One is on the middle, one on the sides.
BANDS=[('Middle','bell',300,-4,1.2),('Sides','high',6000,6,0.8)]
PW,PH=560,200
LO,SPANX=20,1000
def fx(hz): return PW*math.log(hz/LO)/math.log(SPANX)
def one(b,hz,hard=1):
    _,shape,at,gain,q=b
    at=at*math.sqrt(hard); q=q/(1+0.55*(hard-1))
    if shape=='bell': return bell(at,gain,q,hz)
    return shelf(at,gain,hz) if shape=='low' else gain-shelf(at,gain,hz)
def path(fn,span=10):
    pts=[]
    for i in range(0,PW+1,2):
        hz=LO*SPANX**(i/PW); y=PH*0.5-fn(hz)*(PH*0.45)/span
        pts.append(f"{'L' if pts else 'M'}{i} {y:.1f}")
    return ''.join(pts)
def picture(mid,side,on=(True,True),held=False,aria=''):
    # mid, side: how much of the core each half has filled.
    acc=G['touch'] if held else G['ink']
    full=min(1,mid+side)
    hard=1+(1/0.15-1)*0.5*full
    y0=PH*0.5
    Y=lambda db: y0-db*(PH*0.45)/10
    s=[f'<svg role="img" aria-label="{aria}" viewBox="0 0 {PW} {PH+46}" style="width: {PW}px; height: {PH+46}px; flex-shrink: 0">']
    s.append(f'<path d="M0 {y0}H{PW}" stroke="{G["track"]}" stroke-width="1"/>')
    for hz,t in ((100,'100 Hz'),(1000,'1 kHz'),(10000,'10 kHz')):
        s.append(f'<text x="{fx(hz)+4:.0f}" y="{PH-4}" fill="{G["soft"]}" font-size="11">{t}</text>')
    # the middle's band is a whole line, the sides' a line of two strokes laid close: told apart by shape, not hue
    for k,(b,o) in enumerate(zip(BANDS,on)):
        if not o: continue
        if full>0.08:
            s.append(f'<path d="{path(lambda hz: one(b,hz))}" fill="none" stroke="{G["soft"]}" stroke-width="1.5" stroke-dasharray="2 6" stroke-linecap="round"/>')
        d=path(lambda hz: one(b,hz,hard))
        if k==0: s.append(f'<path d="{d}" fill="none" stroke="{acc}" stroke-width="2.25" stroke-linejoin="round"/>')
        else:
            s.append(f'<path d="{d}" fill="none" stroke="{acc}" stroke-width="5" stroke-linejoin="round"/>')
            s.append(f'<path d="{d}" fill="none" stroke="#17171A" stroke-width="1.75" stroke-linejoin="round"/>')
    for k,(b,o) in enumerate(zip(BANDS,on)):
        db=b[3] if b[1]=='bell' else b[3]/2
        x=fx(b[2]); y=Y(db if o else 0)
        if o and k==0: s.append(f'<circle cx="{x:.1f}" cy="{y:.1f}" r="6" fill="{G["ink"]}" stroke="#17171A" stroke-width="3"/>')
        elif o: s.append(f'<circle cx="{x:.1f}" cy="{y:.1f}" r="6.5" fill="#17171A" stroke="{G["ink"]}" stroke-width="2.5"/><circle cx="{x:.1f}" cy="{y:.1f}" r="2" fill="{G["ink"]}"/>')
        else: s.append(f'<circle cx="{x:.1f}" cy="{y:.1f}" r="5" fill="#17171A" stroke="{G["soft"]}" stroke-width="1.5"/>')
        s.append(f'<text x="{x:.1f}" y="{y-14:.1f}" fill="{G["soft"]}" font-size="11" text-anchor="middle">{b[0].lower()}</text>')
    # the core, as one bar in two parts: what the middle put in, and what the sides did
    by=PH+22
    s.append(f'<rect x="0" y="{by}" width="{PW}" height="14" rx="7" fill="{G["track"]}"/>')
    if mid>0.02: s.append(f'<rect x="0" y="{by}" width="{PW*mid:.0f}" height="14" rx="7" fill="{acc}"/>')
    if side>0.02: s.append(f'<rect x="{PW*mid+2:.0f}" y="{by}" width="{PW*side:.0f}" height="14" rx="7" fill="none" stroke="{acc}" stroke-width="2"/>')
    who='the middle' if mid>=side else 'the sides'
    said='The core: nearly empty. Both bands are as they are set' if full<0.1 else f'The core: {round(full*100)}% full, most of it {who}'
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
def tab_(T,name,on):
    return f'<button role="tab" aria-selected="{"true" if on else "false"}" style="flex: 1 1 0; height: 44px; padding: 0 0 8px; border: 0; border-bottom: 3px solid {T["ink"] if on else T["track"]}; background: transparent; color: {T["ink"] if on else T["soft"]}; font-size: 15px; font-weight: 500; text-align: left">{name}</button>'
def pill(T,t,on=False):
    return f'<button style="height: 44px; padding: 0 18px; border: {"0" if on else "1px solid "+T["edge"]}; border-radius: 22px; background: {T["ink"] if on else "transparent"}; color: {T["on"] if on else T["ink"]}; font-size: 13px; font-weight: 500; white-space: nowrap">{t}</button>'
def board(T,title,mid=0.0,side=0.0,held=False,on=(True,True),tab=0):
    aria='A band on the middle and a band on the sides, as they are set' if mid+side<0.08 else 'The two bands as set, dotted, and both moved up by the core they share; the core under them as one bar in two parts, the middle and the sides'
    def m(name,v): return f'<div><div style="font-size: 12px; color: {G["soft"]}">{name}</div><div style="font-size: 26px; font-weight: 500; letter-spacing: -0.03em">{v}<span style="font-size: 12px; color: {G["soft"]}"> dB</span></div></div>'
    meters=f'<div style="display: flex; flex-direction: column; justify-content: flex-end; gap: 10px; flex-grow: 1">{m("Middle","-9" if mid>0.2 else "-22")}{m("Sides","-16")}{m("Out","-10" if mid>0.2 else "-20")}</div>'
    glass=f'''<div style="display: flex; align-items: center; gap: 12px; height: 44px">
<div style="font-size: 26px; font-weight: 600; letter-spacing: -0.03em; font-style: italic">DAP</div>
<div style="font-size: 14px; font-weight: 500">Bifilar</div>
<div style="font-size: 13px; color: {G['soft']}">the middle and the sides on one core</div>
</div>
<div style="display: flex; gap: 24px; flex-grow: 1">{meters}{picture(mid,side,on,held=held,aria=aria)}</div>'''
    names=[b[0] for b in BANDS]+['Core']
    tabs='<div role="tablist" style="display: flex; gap: 14px">'+''.join(tab_(T,n,k==tab) for k,n in enumerate(names))+'</div>'
    if tab==2:
        vals=[value(T,'Share','100','%','100%',held),value(T,'Drive','60','%','60%'),value(T,'Size','120','Hz','35%'),value(T,'Iron','30','%','30%'),value(T,'Mix','100','%','100%')]
    else:
        b=BANDS[tab]; is_on=on[tab]
        sw=f'''<div style="display: flex; flex-direction: column; gap: 8px"><div style="font-size: 13px; color: {T['soft']}">Band</div><button role="switch" aria-checked="{'true' if is_on else 'false'}" style="height: 44px; width: 84px; border-radius: 22px; border: {'0' if is_on else '1px solid '+T['edge']}; background: {T['ink'] if is_on else 'transparent'}; color: {T['on'] if is_on else T['ink']}; font-size: 13px; font-weight: 500">{'On' if is_on else 'Off'}</button></div>'''
        vals=[sw,value(T,'Frequency',str(b[2]),'Hz','55%'),value(T,'Gain',f'{b[3]:.1f}','dB','66%'),value(T,'Width',f'{b[4]:.1f}','Q','30%'),value(T,'Shape',{'bell':'Bell','low':'Low shelf','high':'High shelf'}[b[1]],'','0%')]
    foot=('<span style="color: '+T['ink']+'; font-weight: 600">Share</span> How much of one core the two bands are on. At all of it, a loud middle moves the sides\' band as far as its own; at none, each half has a core to itself.') if held else 'Drag a number to change it. Shift for fine. Double-click it to type one, or its line for the default.'
    sheet=tabs+f'''<div style="display: grid; grid-template-columns: repeat({len(vals)}, minmax(0, 1fr)); gap: 18px; flex-grow: 1; align-items: center">{''.join(vals)}</div>
<div style="display: flex; align-items: center; gap: 12px; min-height: 44px">{pill(T,'Mid/Side')}{pill(T,'Coil')}<div style="flex-grow: 1; font-size: 12px; color: {T['soft']}; line-height: 1.4">{foot}</div></div>'''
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
boards=[('Main.dc.html','Played quietly: both bands as they are set',board(DARK,'Bifilar, played quietly')),
 ('Loud.dc.html','A loud middle: it fills the core and the band on the sides moves with its own',board(DARK,'Bifilar with a loud middle',mid=0.55,side=0.08,tab=1)),
 ('Held.dc.html','The Core tab with Share held: purple for what it shapes',board(DARK,'Bifilar with Share held',mid=0.55,side=0.08,held=True,tab=2)),
 ('Light.dc.html','Light theme, the sides louder than the middle',board(LIGHT,'Bifilar, light theme',mid=0.12,side=0.4,tab=0))]
bd={}; order=[]
for i,(f,t,html) in enumerate(boards):
    open(os.path.join(OUT,f),'w').write(html)
    bd[f]=dict(x=(i%3)*(W+80),y=(i//3)*(H+140),w=W,h=H,title=t,radius=24); order.append(f)
notes={'head':dict(x=0,y=-300,text='Bifilar: the middle and the sides on one core',kind='title1',maxW=3*W+160),
 'n1':dict(x=0,y=2*(H+140),w=540,text='An equaliser with one band on the middle of the sound and one on its sides, each made by a coil, the two coils wound on one core. A loud middle fills the core and the band on the sides moves up and widens with the middle\'s own; loud sides do the same to the middle. So a vocal can open the top of the sides only while it sings, with no detector and no sidechain. A bifilar coil is two wires wound together on one core.'),
 'n2':dict(x=620,y=2*(H+140),w=540,text='The picture: the middle\'s band as a whole line and the sides\' as a line of two strokes, told apart by shape and by a word at each dot, not by colour; each dotted where it is set once the core has moved it. Under them the core as one bar in two parts, filled for what the middle put in and outlined for what the sides did. Mid/Side at the foot is the kit\'s solo and balance; the meters are the two halves.'),
 'n3':dict(x=1240,y=2*(H+140),w=540,text='Open: 1. The name. 2. One band a half, as drawn, or two a half (four dots)? 3. Ironside already has the middle filling a core the sides are wound on, as a choke that narrows the sides. This is bands of an equaliser both ways round. Is that far enough from Ironside, or should this be Ironside grown? Mine, to change if wrong: each band has the switch; Share starts at all of it; the two halves get the same delay and level, as the kit\'s rule has it.')}
idx=dict(v=3,createdOnFiles=dict(v=1,at='2026-12-07T05:30:00Z'),title='Bifilar: the middle and the sides on one core',launch=dict(view='canvas'),pages=[],boards=bd,order=order,notes=notes,designSystems=[])
json.dump(idx,open(os.path.join(OUT,'canvas.json'),'w'))
print('ok')
