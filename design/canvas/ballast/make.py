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
# The three bands: name, shape, pitch, gain, width.
BANDS=[('Low','low',120,5,0.8),('Middle','bell',2500,6,1.5),('Top','high',8000,5,0.8)]
PW,PH=560,200
LO,SPANX=20,1000
def fx(hz): return PW*math.log(hz/LO)/math.log(SPANX)
def one(b,hz,hard=1):
    _,shape,at,gain,q=b
    at=at*math.sqrt(hard); q=q/(1+0.55*(hard-1))
    if shape=='bell': return bell(at,gain,q,hz)
    return shelf(at,gain,hz) if shape=='low' else gain-shelf(at,gain,hz)
def stack(on,hz,hard=1): return sum(one(b,hz,hard) for b,o in zip(BANDS,on) if o)
def path(fn,span=14):
    pts=[]
    for i in range(0,PW+1,2):
        hz=LO*SPANX**(i/PW); y=PH*0.6-fn(hz)*(PH*0.55)/span
        pts.append(f"{'L' if pts else 'M'}{i} {y:.1f}")
    return ''.join(pts)
def picture(key,on,own=0.06,held=False,aria=''):
    # key: how much of the core the key has filled; own: how much the sound itself has.
    acc=G['touch'] if held else G['ink']
    full=min(1,key+own)
    hard=1+(1/0.15-1)*0.5*full
    y0=PH*0.6
    Y=lambda db: y0-db*(PH*0.55)/14
    s=[f'<svg role="img" aria-label="{aria}" viewBox="0 0 {PW} {PH+46}" style="width: {PW}px; height: {PH+46}px; flex-shrink: 0">']
    s.append(f'<path d="M0 {y0}H{PW}" stroke="{G["track"]}" stroke-width="1"/>')
    for hz,t in ((100,'100 Hz'),(1000,'1 kHz'),(10000,'10 kHz')):
        s.append(f'<text x="{fx(hz)+4:.0f}" y="{PH-4}" fill="{G["soft"]}" font-size="11">{t}</text>')
    if full>0.08:
        s.append(f'<path d="{path(lambda hz: stack(on,hz))}" fill="none" stroke="{G["soft"]}" stroke-width="1.5" stroke-dasharray="2 6" stroke-linecap="round"/>')
    s.append(f'<path d="{path(lambda hz: stack(on,hz,hard))}" fill="none" stroke="{acc}" stroke-width="2.25" stroke-linejoin="round"/>')
    # a dot a band: filled when it is on, a ring when it is off
    for b,o in zip(BANDS,on):
        db=b[3] if b[1]=='bell' else b[3]/2
        if o: s.append(f'<circle cx="{fx(b[2]):.1f}" cy="{Y(db):.1f}" r="6" fill="{G["ink"]}" stroke="#17171A" stroke-width="3"/>')
        else: s.append(f'<circle cx="{fx(b[2]):.1f}" cy="{Y(0):.1f}" r="5" fill="#17171A" stroke="{G["soft"]}" stroke-width="1.5"/>')
    # the key, as a strip of the last few seconds along the top
    if key>0.05:
        import random; random.seed(4)
        for n in range(56):
            lvl=max(0,key*(0.35+0.65*abs(math.sin(n*0.37)))*(1 if (n//9)%2==0 else 0.15)+random.uniform(-0.03,0.03))
            s.append(f'<rect x="{n*10}" y="{6}" width="7" height="{max(1,lvl*26):.1f}" rx="1.5" fill="{acc}" fill-opacity="{0.25+0.5*n/56:.2f}"/>')
        s.append(f'<text x="0" y="48" fill="{G["soft"]}" font-size="11">the key, lately</text>')
    # the core, as one bar in two parts: what the key put in, and what the sound did
    by=PH+22
    s.append(f'<rect x="0" y="{by}" width="{PW}" height="14" rx="7" fill="{G["track"]}"/>')
    if key>0.02: s.append(f'<rect x="0" y="{by}" width="{PW*key:.0f}" height="14" rx="7" fill="{acc}"/>')
    if own>0.02: s.append(f'<rect x="{PW*key+2:.0f}" y="{by}" width="{PW*own:.0f}" height="14" rx="7" fill="{acc}" fill-opacity="0.4"/>')
    said='The core: nearly empty. The bands are as they are set' if full<0.1 else f'The core: {round(full*100)}% full, most of it the key'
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
def board(T,title,key=0.0,held=False,on=(False,True,False),tab=1):
    aria='One band of an equaliser, as it is set' if key<0.05 else 'The band as it is set, dotted, and moved up and widened by another track filling its core; the key along the top and the core under it as one bar in two parts'
    loud=key>0.05
    def m(name,v): return f'<div><div style="font-size: 12px; color: {G["soft"]}">{name}</div><div style="font-size: 26px; font-weight: 500; letter-spacing: -0.03em">{v}<span style="font-size: 12px; color: {G["soft"]}"> dB</span></div></div>'
    meters=f'<div style="display: flex; flex-direction: column; justify-content: flex-end; gap: 10px; flex-grow: 1">{m("Key","-8" if loud else "-60")}{m("In","-14")}{m("Out","-13" if loud else "-12")}</div>'
    glass=f'''<div style="display: flex; align-items: center; gap: 12px; height: 44px">
<div style="font-size: 26px; font-weight: 600; letter-spacing: -0.03em; font-style: italic">DAP</div>
<div style="font-size: 14px; font-weight: 500">Ballast</div>
<div style="font-size: 13px; color: {G['soft']}">bands another track moves</div>
</div>
<div style="display: flex; gap: 24px; flex-grow: 1">{meters}{picture(key,on,held=held,aria=aria)}</div>'''
    names=[b[0] for b in BANDS]+['Core']
    tabs='<div role="tablist" style="display: flex; gap: 14px">'+''.join(tab_(T,n,k==tab) for k,n in enumerate(names))+'</div>'
    if tab==3:
        vals=[value(T,'Key','70','%','70%',held),value(T,'Drive','20','%','20%'),value(T,'Size','120','Hz','35%'),value(T,'Iron','30','%','30%'),value(T,'Mix','100','%','100%')]
    else:
        b=BANDS[tab]; is_on=on[tab]
        sw=f'''<div style="display: flex; flex-direction: column; gap: 8px"><div style="font-size: 13px; color: {T['soft']}">Band</div><button role="switch" aria-checked="{'true' if is_on else 'false'}" style="height: 44px; width: 84px; border-radius: 22px; border: {'0' if is_on else '1px solid '+T['edge']}; background: {T['ink'] if is_on else 'transparent'}; color: {T['on'] if is_on else T['ink']}; font-size: 13px; font-weight: 500">{'On' if is_on else 'Off'}</button></div>'''
        vals=[sw,value(T,'Frequency',str(b[2]),'Hz','55%'),value(T,'Gain',f'{b[3]:.1f}','dB','66%'),value(T,'Width',f'{b[4]:.1f}','Q','30%'),value(T,'Shape',{'bell':'Bell','low':'Low shelf','high':'High shelf'}[b[1]],'','0%')]
    foot=('<span style="color: '+T['ink']+'; font-weight: 600">Key</span> How hard the key is pushed into the core the three bands share. It is never heard: it only fills the iron, and every band that is on gives way for as long as it sounds.') if held else 'Drag a number to change it. Shift for fine. Double-click it to type one, or its line for the default.'
    sheet=tabs+f'''<div style="display: grid; grid-template-columns: repeat({len(vals)}, minmax(0, 1fr)); gap: 18px; flex-grow: 1; align-items: center">{''.join(vals)}</div>
<div style="display: flex; align-items: center; gap: 12px; min-height: 44px">{pill(T,'Sidechain',key>0.05)}{pill(T,'Coil')}<div style="flex-grow: 1; font-size: 12px; color: {T['soft']}; line-height: 1.4">{foot}</div></div>'''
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
boards=[('Main.dc.html','As it starts: one band on, no sidechain',board(DARK,'Ballast as it starts')),
 ('Keyed.dc.html','The sidechain sounding, all three bands on: they give way together',board(DARK,'Ballast with the key sounding',key=0.62,on=(True,True,True))),
 ('Held.dc.html','The Core tab with Key held: purple for what it shapes',board(DARK,'Ballast with Key held',key=0.62,held=True,on=(True,True,True),tab=3)),
 ('Off.dc.html','A band that is off: a ring where its dot was, and no part in the sound',board(DARK,'Ballast with the top band off',key=0.4,on=(True,True,False),tab=2)),
 ('Light.dc.html','Light theme',board(LIGHT,'Ballast, light theme',key=0.4,on=(True,True,True),tab=0))]
bd={}; order=[]
for i,(f,t,html) in enumerate(boards):
    open(os.path.join(OUT,f),'w').write(html)
    bd[f]=dict(x=(i%3)*(W+80),y=(i//3)*(H+140),w=W,h=H,title=t,radius=24); order.append(f)
notes={'head':dict(x=0,y=-300,text='Ballast: bands another track moves',kind='title1',maxW=3*W+160),
 'n1':dict(x=0,y=2*(H+140),w=540,text='Three bands of an equaliser made by coils on one core, with one more winding on it that a key is sent through. The key is never heard here. It only fills the iron, so for as long as it sounds every band that is on moves up and widens, leaving less of it where it was set, and comes back when the key stops. Where a ducker turns a track down, this moves bands of it out of the way.'),
 'n2':dict(x=620,y=2*(H+140),w=540,text='The picture: the bands as set, dotted, and as the core has them now; the key along the top as its last few seconds; the core as one bar in two parts, what the key put in and, fainter, what the sound itself did. Each band has a switch on its tab. Off, its dot is a ring on the line of nothing and it has no part in the sound or the core.'),
 'n3':dict(x=1240,y=2*(H+140),w=540,text='Decided on 7 December: the name is Ballast; three bands on the keyed core, each with a switch, and a band that is off has no effect at all (a principle for every plugin with bands of its own, where it makes sense); with no sidechain routed the key is the sound itself between the pitches the Sidechain sheet sets. Mine, to change if wrong: it starts with the middle band on and the other two off; all three have the switch, not only two; Output is on the knob by the meters.')}
idx=dict(v=3,createdOnFiles=dict(v=1,at='2026-12-07T05:30:00Z'),title='Ballast: bands another track moves',launch=dict(view='canvas'),pages=[],boards=bd,order=order,notes=notes,designSystems=[])
json.dump(idx,open(os.path.join(OUT,'canvas.json'),'w'))
print('ok')
