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
LOW,TOP=8.0,5.0
PW,PH=560,200
LO,SPANX=20,1000
def fx(hz): return PW*math.log(hz/LO)/math.log(SPANX)
def curve(hz,keep=1.0):
    # what a lift of g dB becomes when the core passes `keep` of what it adds
    def kept(db): return 20*math.log10(1+(10**(db/20)-1)*keep)
    lo=shelf(100,LOW,hz); hi=TOP-shelf(8000,TOP,hz)
    return kept(lo)+kept(hi)
def path(fn,span=10,close=False):
    pts=[]
    for i in range(0,PW+1,2):
        hz=LO*SPANX**(i/PW); y=PH*0.78-fn(hz)*(PH*0.7)/span
        pts.append(f"{'L' if pts else 'M'}{i} {y:.1f}")
    return ''.join(pts)+(f'L{PW} {PH*0.78}L0 {PH*0.78}Z' if close else '')
def picture(full,held=False,aria=''):
    acc=G['touch'] if held else G['ink']
    keep=1/(1+(1/0.15-1)*0.5*full)
    y0=PH*0.78
    s=[f'<svg role="img" aria-label="{aria}" viewBox="0 0 {PW} {PH+46}" style="width: {PW}px; height: {PH+46}px; flex-shrink: 0">']
    s.append(f'<path d="M0 {y0}H{PW}" stroke="{G["track"]}" stroke-width="1"/>')
    for hz,t in ((100,'100 Hz'),(1000,'1 kHz'),(10000,'10 kHz')):
        s.append(f'<text x="{fx(hz)+4:.0f}" y="{PH-4}" fill="{G["soft"]}" font-size="11">{t}</text>')
    # the least it can be: what a full core still passes
    s.append(f'<path d="{path(lambda hz: curve(hz,0.15))}" fill="none" stroke="{G["track"]}" stroke-width="1.5"/>')
    # as it is set, which is how it is played quietly
    if full>0.08:
        s.append(f'<path d="{path(lambda hz: curve(hz))}" fill="none" stroke="{G["soft"]}" stroke-width="1.5" stroke-dasharray="2 6" stroke-linecap="round"/>')
    s.append(f'<path d="{path(lambda hz: curve(hz,keep),close=True)}" fill="{acc}" fill-opacity="0.12"/>')
    s.append(f'<path d="{path(lambda hz: curve(hz,keep))}" fill="none" stroke="{acc}" stroke-width="2.25" stroke-linejoin="round"/>')
    s.append(f'<text x="2" y="{y0-LOW*(PH*0.7)/10-8:.0f}" fill="{G["soft"]}" font-size="11">played quietly</text>')
    s.append(f'<text x="2" y="{y0-1.8*(PH*0.7)/10+14:.0f}" fill="{G["soft"]}" font-size="11">core full</text>')
    by=PH+22
    s.append(f'<rect x="0" y="{by}" width="{PW}" height="14" rx="7" fill="{G["track"]}"/>')
    if full>0.02: s.append(f'<rect x="0" y="{by}" width="{PW*full:.0f}" height="14" rx="7" fill="{acc}"/>')
    said='The core: nearly empty. The contour is all there' if full<0.1 else f'The core: {round(full*100)}% full. The bass lift is at {curve(40,keep):.1f} of {LOW:.0f} dB'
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
    aria='A lift of the bass and of the top, as it is set' if full<0.08 else 'The lift of the bass and of the top, dotted as it is set and solid as the core has it now, lower; a faint line for the least it can be; the core under it as one bar'
    loud=full>0.3
    def m(name,v): return f'<div><div style="font-size: 12px; color: {G["soft"]}">{name}</div><div style="font-size: 26px; font-weight: 500; letter-spacing: -0.03em">{v}<span style="font-size: 12px; color: {G["soft"]}"> dB</span></div></div>'
    meters=f'<div style="display: flex; flex-direction: column; justify-content: flex-end; gap: 10px; flex-grow: 1">{m("In","-8" if loud else "-32")}{m("Out","-7" if loud else "-27")}</div>'
    glass=f'''<div style="display: flex; align-items: center; gap: 12px; height: 44px">
<div style="font-size: 26px; font-weight: 600; letter-spacing: -0.03em; font-style: italic">DAP</div>
<div style="font-size: 14px; font-weight: 500">Small Hours</div>
<div style="font-size: 13px; color: {G['soft']}">a loudness contour that steps back by itself</div>
</div>
<div style="display: flex; gap: 24px; flex-grow: 1">{meters}{picture(full,held=held,aria=aria)}</div>'''
    vals=[value(T,'Bass','8.0','dB','44%'),value(T,'Under','100','Hz','30%'),value(T,'Top','5.0','dB','28%'),value(T,'Over','8000','Hz','80%'),value(T,'Drive','70','%','70%',held),value(T,'Mix','100','%','100%')]
    foot=('<span style="color: '+T['ink']+'; font-weight: 600">Drive</span> How hard the sound is pushed into the core. The harder, the sooner the contour steps back as the sound gets louder. At nothing it never does, and this is two plain shelves.') if held else 'Drag a number to change it. Shift for fine. Double-click it to type one, or its line for the default.'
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
boards=[('Main.dc.html','Played quietly: the contour is all there',board(DARK,'Small Hours, played quietly')),
 ('Loud.dc.html','Played loud: the core fills and the contour steps back',board(DARK,'Small Hours, played loud',full=0.75)),
 ('Held.dc.html','Drive held: purple for what it shapes',board(DARK,'Small Hours with Drive held',full=0.75,held=True)),
 ('Light.dc.html','Light theme, half way',board(LIGHT,'Small Hours, light theme',full=0.4))]
bd={}; order=[]
for i,(f,t,html) in enumerate(boards):
    open(os.path.join(OUT,f),'w').write(html)
    bd[f]=dict(x=(i%3)*(W+80),y=(i//3)*(H+140),w=W,h=H,title=t,radius=24); order.append(f)
notes={'head':dict(x=0,y=-300,text='Small Hours: a loudness contour that steps back by itself',kind='title1',maxW=3*W+160),
 'n1':dict(x=0,y=2*(H+140),w=540,text='A loudness contour lifts the bass and the top, because played quietly the ear loses both. It should ease as the sound gets louder, and on a hi-fi that is a knob ganged to the volume. Here it is two shelves made by coils on one core, each taken off a second winding: the louder the sound, the fuller the core, the less of each lift the winding is given. No detector, and nothing to set for attack or release.'),
 'n2':dict(x=620,y=2*(H+140),w=540,text='The picture: the contour as it is set, dotted, which is how it is when played quietly; the contour as the core has it now, solid and filled under; and a faint line for the least it can be, what a full core still passes. Under it the core as one bar, with the bass lift now, in dB, against what it was set to. Measured in the kit: 8 dB under 100 Hz falls to about 3 dB under a loud low note, and 5 dB at the top to about 1 dB.'),
 'n3':dict(x=1240,y=2*(H+140),w=540,text='Decided on 7 December: the name is Small Hours; the two corners are settings (Under, Over); and both lifts are on one core, so it is the bass that takes the contour away, off both. Mine, to change if wrong: lifts only, no cuts; Output is on the knob by the meters; Drive starts at 70 and Size at 500 Hz.')}
idx=dict(v=3,createdOnFiles=dict(v=1,at='2026-12-05T07:00:00Z'),title='Small Hours: a loudness contour that steps back by itself',launch=dict(view='canvas'),pages=[],boards=bd,order=order,notes=notes,designSystems=[])
json.dump(idx,open(os.path.join(OUT,'canvas.json'),'w'))
print('ok')
