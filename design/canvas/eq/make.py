import math, json, os
OUT=os.path.dirname(os.path.abspath(__file__))
W,H=900,620
DARK=dict(ground='#0B0B0D',glass='#17171A',gedge='1px solid #25252A',sheet='#28282D',ink='#F4F4F6',soft='#A3A3AE',track='#3D3D45',edge='#4A4A53',touch='#B3A1FF',shadow='0 -12px 30px -10px rgba(0,0,0,0.7), 0 0 0 1px #34343B',on='#151518')
LIGHT=dict(ground='#D9D9DE',glass='#151518',gedge='0',sheet='#F6F6F8',ink='#151518',soft='#5B5B66',track='#DADAE0',edge='#C9C9D0',touch='#6142D6',shadow='0 -10px 30px -12px rgba(0,0,0,0.45)',on='#F6F6F8')
G=dict(ink='#F4F4F6',soft='#9494A0',line='#2A2A30',touch='#B3A1FF',track='#34343B',pill='#232328')
PW,PH=812,250
def fx(hz): return PW*math.log(hz/20)/math.log(1000)
def fy(db): return PH/2-db*(PH/2)/21
def power(c,x): return (c[0]-c[2]*x*x)**2+(c[1]*x)**2
def band_db(b,hz):
    x=hz/b['hz']; q=b.get('q',0.71); r=10**(b.get('gain',0)/40)
    k=b['shape']
    if k=='bell': p=power([1,r/q,1],x)/power([1,1/(r*q),1],x)
    elif k=='high shelf': p=r*r*power([1,math.sqrt(r)/.7071,r],x)/power([r,math.sqrt(r)/.7071,1],x)
    elif k=='low shelf': p=r*r*power([r,math.sqrt(r)/.7071,1],x)/power([1,math.sqrt(r)/.7071,r],x)
    elif k=='low cut': p=x**4/power([1,1/1.31,1],x)*x**4/power([1,1/.54,1],x)
    elif k=='high cut': p=1/power([1,1/1.31,1],x)/power([1,1/.54,1],x)
    return 10*math.log10(max(p,1e-9))
def path(fn,close=False):
    pts=[]
    for i in range(0,PW+1,4):
        hz=20*1000**(i/PW); pts.append(f"{'L' if pts else 'M'}{i} {max(-6,min(PH+6,fy(fn(hz)))):.1f}")
    d=''.join(pts)
    return d+(f"L{PW} {PH/2}L0 {PH/2}Z" if close else '')
def columns(seed=0):
    out=[]
    for i in range(58):
        x=i*14+1
        lvl=0.22+0.55*math.exp(-((x-250)/270)**2)+0.09*math.sin(i*1.7+seed)+0.05*math.sin(i*0.6)
        h=max(6,lvl*PH*0.68)
        out.append(f'<rect x="{x}" y="{PH-h:.1f}" width="9" height="{h:.1f}" rx="2" fill="{G["ink"]}" fill-opacity="0.14"/>')
    return '\n'.join(out)
def grid():
    s=[]
    for db in (12,-12):
        s.append(f'<path d="M0 {fy(db):.1f}H{PW}" stroke="{G["line"]}" stroke-width="1"/>')
    s.append(f'<path d="M0 {PH/2}H{PW}" stroke="{G["track"]}" stroke-width="1"/>')
    for db,t in ((12,'+12'),(0,'0 dB'),(-12,'-12')):
        s.append(f'<text x="6" y="{fy(db)-5:.1f}" font-size="11" fill="{G["soft"]}">{t}</text>')
    for hz,t in ((100,'100 Hz'),(1000,'1 kHz'),(10000,'10 kHz')):
        s.append(f'<path d="M{fx(hz):.1f} {PH-8}V{PH}" stroke="{G["track"]}" stroke-width="1"/>')
        s.append(f'<text x="{fx(hz)+5:.1f}" y="{PH-3}" font-size="11" fill="{G["soft"]}">{t}</text>')
    return '\n'.join(s)
def picture(bands,sel,held=False,moved=None,label=None,aria='',seed=0):
    total=lambda hz: sum(band_db(b,hz) for b in bands)
    s=[f'<svg role="img" aria-label="{aria}" viewBox="0 0 {PW} {PH}" style="width: 100%; height: {PH}px; display: block">',columns(seed),grid()]
    b=bands[sel]
    if held:
        s.append(f'<path d="{path(lambda hz: band_db(b,hz),True)}" fill="{G["touch"]}" fill-opacity="0.22"/>')
    elif moved is None:
        s.append(f'<path d="{path(lambda hz: band_db(b,hz))}" fill="none" stroke="{G["soft"]}" stroke-width="1.5" stroke-dasharray="2 6" stroke-linecap="round"/>')
    if moved is not None:
        # where it goes at most, dashed; where it is now is the curve itself
        end=dict(b,gain=b['gain']+moved['range']); now=dict(b,gain=b['gain']+moved['now'])
        others=lambda hz: sum(band_db(o,hz) for i,o in enumerate(bands) if i!=sel)
        s.append(f'<path d="{path(lambda hz: others(hz)+band_db(end,hz))}" fill="none" stroke="{G["soft"]}" stroke-width="1.5" stroke-dasharray="2 6" stroke-linecap="round"/>')
        s.append(f'<path d="{path(lambda hz: others(hz)+band_db(b,hz))}" fill="none" stroke="{G["soft"]}" stroke-width="1.5"/>')
        s.append(f'<path d="{path(lambda hz: others(hz)+band_db(now,hz))}" fill="none" stroke="{G["ink"]}" stroke-width="2" stroke-linejoin="round"/>')
        x=fx(b['hz']); y0=fy(others(b['hz'])+b['gain']); y1=fy(others(b['hz'])+now['gain'])
        s.append(f'<path d="M{x:.1f} {y0:.1f}V{y1:.1f}" stroke="{G["ink"]}" stroke-width="3" stroke-linecap="round"/>')
    else:
        s.append(f'<path d="{path(total)}" fill="none" stroke="{G["ink"]}" stroke-width="2" stroke-linejoin="round"/>')
    for i,o in enumerate(bands):
        x=fx(o['hz']); y=fy(total(o['hz'])) if o['shape'] not in('low cut','high cut') else fy(-3)
        if moved is not None and i==sel:
            y=fy(sum(band_db(q,o['hz']) for j,q in enumerate(bands) if j!=sel)+o['gain']+moved['now'])
        on=i==sel
        fill=G['touch'] if (on and held) else G['ink']
        s.append(f'<circle cx="{x:.1f}" cy="{y:.1f}" r="{9 if on else 6}" fill="{fill}" stroke="#151518" stroke-width="3"/>')
        if on and not held:
            s.append(f'<circle cx="{x:.1f}" cy="{y:.1f}" r="13" fill="none" stroke="{G["ink"]}" stroke-width="1.5"/>')
    if label:
        x=min(max(fx(b['hz']),70),PW-70); w=len(label)*6.6+26
        col=G['touch'] if held else G['pill']; tc='#151518' if held else G['ink']
        s.append(f'<rect x="{x-w/2:.1f}" y="14" width="{w:.1f}" height="24" rx="12" fill="{col}"/>')
        s.append(f'<text x="{x:.1f}" y="30" text-anchor="middle" font-size="12" font-weight="600" fill="{tc}">{label}</text>')
    s.append('</svg>')
    return '\n'.join(s)
def value(T,name,text,unit,frm,fill,touched=False,wide=False):
    ink=T['touch'] if touched else T['ink']; lab=T['touch'] if touched else T['soft']
    return f'''<div style="display: flex; flex-direction: column; gap: 8px">
<div style="font-size: 13px; color: {lab}; font-weight: {600 if touched else 400}">{name}</div>
<div style="font-size: {30 if wide else 38}px; font-weight: 500; letter-spacing: -0.04em; line-height: 1; color: {ink}; white-space: nowrap">{text}<span style="font-size: 14px; letter-spacing: 0"> {unit}</span></div>
<div style="position: relative; height: 3px; border-radius: 2px; background: {T['track']}"><div style="position: absolute; left: {frm}; width: {fill}; height: 3px; border-radius: 2px; background: {ink}"></div></div>
</div>'''
def pills(T,names,on,label):
    out=[f'<div role="group" aria-label="{label}" style="display: flex; gap: 6px">']
    for n in names:
        sel=n==on
        out.append(f'<button aria-pressed="{"true" if sel else "false"}" style="height: 44px; min-width: 44px; padding: 0 14px; border: {"0" if sel else "1px solid "+T["edge"]}; border-radius: 22px; background: {T["ink"] if sel else "transparent"}; color: {T["on"] if sel else T["ink"]}; font-size: 13px; font-weight: 500">{n}</button>')
    out.append('</div>'); return '\n'.join(out)
def switch(T,name,on):
    knob='left: 23px' if on else 'left: 3px'
    return f'''<button aria-pressed="{"true" if on else "false"}" style="height: 44px; padding: 0; border: 0; background: transparent; color: {T['ink']}; display: flex; align-items: center; gap: 10px; font-size: 13px; font-weight: 500; white-space: nowrap; flex-shrink: 0">
<span style="position: relative; width: 46px; height: 26px; border-radius: 13px; background: {T['ink'] if on else T['track']}; display: block"><span style="position: absolute; top: 3px; {knob}; width: 20px; height: 20px; border-radius: 10px; background: {T['on'] if on else T['ink']}; display: block"></span></span>
{name} {"on" if on else "off"}</button>'''
def round_btn(T,label,d):
    return f'<button aria-label="{label}" style="width: 44px; height: 44px; border: 1px solid {T["edge"]}; border-radius: 22px; background: transparent; color: {T["ink"]}; display: flex; align-items: center; justify-content: center; padding: 0"><svg aria-hidden="true" viewBox="0 0 20 20" style="width: 20px; height: 20px"><path d="{d}" fill="none" stroke="currentColor" stroke-width="1.6" stroke-linecap="round" stroke-linejoin="round"/></svg></button>'
PREV='M12 5 7 10l5 5'; NEXT='M8 5l5 5-5 5'; PLUS='M10 4.5v11M4.5 10h11'; BIN='M5 6.5h10M8 6.5V5h4v1.5M6.5 6.5l.6 9h5.8l.6-9'
CHEV='M5 8l5 5 5-5'
def chev(): return f'<svg aria-hidden="true" viewBox="0 0 20 20" style="width: 14px; height: 14px"><path d="{CHEV}" fill="none" stroke="currentColor" stroke-width="1.8" stroke-linecap="round" stroke-linejoin="round"/></svg>'
def phase_pill(opened):
    bg=G['ink'] if opened else G['pill']; fg='#151518' if opened else G['ink']
    return f'<button aria-haspopup="dialog" aria-expanded="{"true" if opened else "false"}" style="height: 44px; padding: 0 12px 0 14px; border: 0; border-radius: 22px; background: {bg}; color: {fg}; font-size: 13px; font-weight: 500; display: flex; align-items: center; gap: 8px"><svg aria-hidden="true" viewBox="0 0 28 20" style="width: 28px; height: 20px"><path d="M2 10H9M19 10H26M9 10C11 10 12 4 14 4S17 16 19 10" fill="none" stroke="currentColor" stroke-width="1.6" stroke-linecap="round" stroke-linejoin="round"/></svg>Linear, 85 ms late{chev()}</button>'
def part_icon(kind,size=1.0):
    w=f'style="width: {28*size:.0f}px; height: {20*size:.0f}px; flex-shrink: 0"'
    o='fill="none" stroke="currentColor" stroke-width="1.5"'; f='fill="currentColor" stroke="currentColor" stroke-width="1.5"'
    if kind in('Both','Left','Right'):
        l=f if kind in('Both','Left') else o; r=f if kind in('Both','Right') else o
        body=f'<circle cx="8" cy="10" r="5.5" {l}/><circle cx="20" cy="10" r="5.5" {r}/>'
    else:
        lens='M14 4.26A7 7 0 0 1 14 15.74A7 7 0 0 1 14 4.26Z'
        two='M3 10a7 7 0 1 0 14 0a7 7 0 1 0-14 0ZM11 10a7 7 0 1 0 14 0a7 7 0 1 0-14 0Z'
        fill=f'<path d="{lens}" fill="currentColor"/>' if kind=='Mid' else f'<path d="{two}" fill="currentColor" fill-rule="evenodd"/>'
        body=fill+f'<circle cx="10" cy="10" r="7" {o}/><circle cx="18" cy="10" r="7" {o}/>'
    return f'<svg aria-hidden="true" viewBox="0 0 28 20" {w}>{body}</svg>'
SHAPES={'bell':'M2 14C8 14 9 5 14 5S20 14 26 14','low cut':'M2 16C8 16 9 6 14 6H26','high shelf':'M2 14H9C14 14 14 6 19 6H26','high cut':'M2 6H14C19 6 20 16 26 16','low shelf':'M2 6H9C14 6 14 14 19 14H26'}
def shape_icon(kind): return f'<svg aria-hidden="true" viewBox="0 0 28 20" style="width: 28px; height: 20px; flex-shrink: 0"><path d="{SHAPES[kind]}" fill="none" stroke="currentColor" stroke-width="1.6" stroke-linecap="round" stroke-linejoin="round"/></svg>'
def pop(T,side,top,width,inner,label):
    return f'<div role="dialog" aria-label="{label}" style="position: absolute; {side}; top: {top}px; width: {width}px; box-sizing: border-box; border-radius: 22px; background: {T["sheet"]}; color: {T["ink"]}; padding: 8px; display: flex; flex-direction: column; box-shadow: 0 18px 40px -10px rgba(0,0,0,0.6), 0 0 0 1px {T["edge"]}">{inner}</div>'
phase_open=False
def header(name='Kit EQ',note='the kit\'s equaliser'):
    tool=lambda t: f'<div style="height: 36px; min-width: 36px; padding: 0 12px; border-radius: 18px; background: {G["pill"]}; color: {G["ink"]}; font-size: 13px; font-weight: 500; display: flex; align-items: center; justify-content: center; box-sizing: border-box">{t}</div>'
    return f'''<div style="display: flex; align-items: center; gap: 12px; height: 44px">
<div style="font-size: 26px; font-weight: 600; letter-spacing: -0.03em; font-style: italic">DAP</div>
<div style="font-size: 14px; color: {G['ink']}; font-weight: 500">{name}</div>
<div style="font-size: 13px; color: {G['soft']}">{note}</div>
<div style="flex-grow: 1"></div>
{tool('Init')}{tool('A  B')}{phase_pill(phase_open) if name=='Kit EQ' else ''}{tool('On')}
</div>'''
def page(title,T,pic,sheet,sheet_top=352,glass_h=404,extra=''):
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
<div style="position: absolute; left: 18px; top: 18px; width: {W-36}px; height: {glass_h}px; box-sizing: border-box; border-radius: 28px; background: {T['glass']}; border: {T['gedge']}; color: {G['ink']}; padding: 16px 26px; display: flex; flex-direction: column; gap: 8px">
{pic}
</div>
<div style="position: absolute; left: 44px; top: {sheet_top}px; width: {W-88}px; height: {H-sheet_top-20}px; box-sizing: border-box; border-radius: 26px; background: {T['sheet']}; padding: 14px 26px 16px; display: flex; flex-direction: column; gap: 12px; box-shadow: {T['shadow']}">
{sheet}
</div>
{extra}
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
BANDS=[dict(shape='low cut',hz=45),dict(shape='bell',hz=220,gain=-4,q=1.4),dict(shape='bell',hz=2400,gain=6,q=1.2),dict(shape='bell',hz=6200,gain=-3,q=3),dict(shape='high shelf',hz=11000,gain=4)]
def row1(T,n,of,place='Both',follows=False,tab=None,opened=None):
    tabs=pills(T,['Band','Level'],tab,'What is shown for this band') if tab else ''
    def sel(inner,label,on):
        return f'<button aria-haspopup="listbox" aria-expanded="{"true" if on else "false"}" aria-label="{label}" style="height: 44px; padding: 0 12px 0 14px; border: {"0" if on else "1px solid "+T["edge"]}; border-radius: 22px; background: {T["ink"] if on else "transparent"}; color: {T["on"] if on else T["ink"]}; font-size: 13px; font-weight: 500; display: flex; align-items: center; gap: 8px">{inner}{chev()}</button>'
    return f'''<div style="display: flex; align-items: center; gap: 8px">
{round_btn(T,'The band before',PREV)}
{sel(f"Band {n} of {of}",'Choose a band',opened=='bands')}
{round_btn(T,'The band after',NEXT)}
{round_btn(T,'Add a band',PLUS)}
{round_btn(T,'Take this band away',BIN)}
<div style="flex-grow: 1"></div>
{tabs}
{sel(part_icon(place)+place,'The part of the sound this band works on',opened=='part')}
</div>'''
def foot(T,text,right=''):
    return f'<div style="display: flex; align-items: center; gap: 14px; min-height: 44px"><div style="flex-grow: 1; font-size: 12px; color: {T["soft"]}; line-height: 1.4">{text}</div>{right}</div>'
def grid4(T,vals,cols=4):
    return f'<div style="display: grid; grid-template-columns: repeat({cols}, minmax(0, 1fr)); gap: 22px; flex-grow: 1; align-items: center">'+'\n'.join(vals)+'</div>'
def rest(T,title):
    pic=header()+picture(BANDS,2,label='Band 3',aria='The sound as columns, the curve over it in ink, five bands as dots, the third chosen with a ring and its own shape dotted')
    sheet=row1(T,3,5)+grid4(T,[value(T,'Frequency','2.4','kHz','0%','69%'),value(T,'Gain','+6.0','dB','50%','10%'),value(T,'Width','1.2','Q','0%','42%'),value(T,'Shape','Bell','','0%','0%')])+foot(T,'Double-click the glass to add a band there. Drag a dot to move it; the wheel over a dot is its width. Right-click a dot for its shape.',switch(T,'Follows level',False))
    return page(title,T,pic,sheet)
def held(T,title):
    pic=header()+picture(BANDS,2,held=True,label='2.4 kHz  +6.0 dB',aria='The third band being dragged: its dot, its own shape and its readout are purple')
    sheet=row1(T,3,5)+grid4(T,[value(T,'Frequency','2.4','kHz','0%','69%',True),value(T,'Gain','+6.0','dB','50%','10%',True),value(T,'Width','1.2','Q','0%','42%'),value(T,'Shape','Bell','','0%','0%')])+foot(T,'<span style="color: '+T['ink']+'; font-weight: 600">Frequency and Gain</span> Dragging a dot moves both at once. Hold Shift for a tenth of the speed, Ctrl to keep the pitch and move the gain alone.',switch(T,'Follows level',False))
    return page(title,T,pic,sheet)
def cut(T,title):
    pic=header()+picture(BANDS,0,label='Band 1',aria='The first band, a low cut, chosen')
    sheet=row1(T,1,5,place='Side')+grid4(T,[value(T,'Frequency','45','Hz','0%','12%'),value(T,'Slope','24','dB / oct','0%','25%'),value(T,'Ring','0.71','Q','0%','30%'),value(T,'Shape','Low cut','','0%','0%')])+foot(T,'A cut has a slope where a bell has a gain, from 6 to 96 dB an octave. This one is on the sides alone: the middle keeps its bass.',switch(T,'Follows level',False))
    return page(title,T,pic,sheet)
def level(T,title):
    b=[dict(x) for x in BANDS]; b[3]=dict(shape='bell',hz=6200,gain=0,q=3)
    pic=header()+picture(b,3,moved=dict(range=-9,now=-5.2),label='5.2 dB down now',aria='The fourth band follows the level: a faint line where it was set, a dotted one where it goes at most, the curve where it is now, and a stem from its dot showing how far it has moved')
    sheet=row1(T,4,5,place='Mid',tab='Level')+grid4(T,[value(T,'Threshold','-30','dB','0%','50%',wide=True),value(T,'Range','-9.0','dB','35%','15%',wide=True),value(T,'Reach','12','dB','0%','30%',wide=True),value(T,'Attack','10','ms','0%','22%',wide=True),value(T,'Release','120','ms','0%','40%',wide=True)],5)+foot(T,'',pills(T,['Over','Under'],'Over','Moves as the level goes over the threshold, or under it')+switch(T,'Against the whole sound',True)+switch(T,'Key',False)+switch(T,'Follows level',True))
    return page(title,T,pic,sheet)
def bands_open(T,title):
    pic=header()+picture(BANDS,2,label='Band 3',aria='Five bands, the third chosen')
    sheet=row1(T,3,5,opened='bands')+grid4(T,[value(T,'Frequency','2.4','kHz','0%','69%'),value(T,'Gain','+6.0','dB','50%','10%'),value(T,'Width','1.2','Q','0%','42%'),value(T,'Shape','Bell','','0%','0%')])+foot(T,'The list is every band, lowest first. Past seven it scrolls.',switch(T,'Follows level',False))
    rows=[(1,'low cut','45 Hz','24 dB / oct','Side',False),(2,'bell','220 Hz','-4.0 dB','Both',False),(3,'bell','2.4 kHz','+6.0 dB','Both',False),(4,'bell','6.2 kHz','follows level','Mid',True),(5,'high shelf','11 kHz','+4.0 dB','Both',False)]
    inner=''
    for n,shape,hz,gain,part,dyn in rows:
        on=n==3
        inner+=f'''<button role="option" aria-selected="{"true" if on else "false"}" style="height: 44px; padding: 0 14px; border: 0; border-radius: 16px; background: {T['ink'] if on else 'transparent'}; color: {T['on'] if on else T['ink']}; display: flex; align-items: center; gap: 12px; font-size: 14px; font-weight: 500; text-align: left"><span style="width: 18px">{n}</span>{shape_icon(shape)}<span style="width: 76px">{hz}</span><span style="flex-grow: 1; color: {T['on'] if on else T['soft']}; font-weight: 400">{gain}</span>{part_icon(part)}</button>'''
    inner+=f'''<button style="height: 46px; margin-top: 4px; padding: 0 14px; border: 1px dashed {T['edge']}; border-radius: 16px; background: transparent; color: {T['ink']}; display: flex; align-items: center; gap: 12px; font-size: 14px; font-weight: 500"><svg aria-hidden="true" viewBox="0 0 20 20" style="width: 18px; height: 18px"><path d="{PLUS}" fill="none" stroke="currentColor" stroke-width="1.6" stroke-linecap="round"/></svg>Add a band</button>'''
    return page(title,T,pic,sheet,extra=pop(T,'left: 122px',76,380,inner,'The bands'))
def part_open(T,title):
    pic=header()+picture(BANDS,0,label='Band 1',aria='The first band, a low cut, chosen')
    sheet=row1(T,1,5,place='Side',opened='part')+grid4(T,[value(T,'Frequency','45','Hz','0%','12%'),value(T,'Slope','24','dB / oct','0%','25%'),value(T,'Ring','0.71','Q','0%','30%'),value(T,'Shape','Low cut','','0%','0%')])+foot(T,'Closed, the selector shows the part this band is on: its picture and its name.',switch(T,'Follows level',False))
    rows=[('Both','left and right alike'),('Left','the left alone'),('Right','the right alone'),('Mid','what the two sides share'),('Side','what differs between them')]
    inner=''
    for name,note in rows:
        on=name=='Side'
        inner+=f'''<button role="option" aria-selected="{"true" if on else "false"}" style="height: 50px; padding: 0 14px; border: 0; border-radius: 16px; background: {T['ink'] if on else 'transparent'}; color: {T['on'] if on else T['ink']}; display: flex; align-items: center; gap: 14px; font-size: 14px; font-weight: 500; text-align: left">{part_icon(name,1.2)}<span style="width: 50px">{name}</span><span style="color: {T['on'] if on else T['soft']}; font-weight: 400; font-size: 13px">{note}</span></button>'''
    return page(title,T,pic,sheet,extra=pop(T,'right: 70px',90,330,inner,'The part of the sound this band works on'))
def phase(T,title):
    global phase_open
    phase_open=True
    pic=header()+picture(BANDS,2,label='Band 3',aria='Five bands, the third chosen')
    phase_open=False
    sheet=row1(T,3,5)+grid4(T,[value(T,'Frequency','2.4','kHz','0%','69%'),value(T,'Gain','+6.0','dB','50%','10%'),value(T,'Width','1.2','Q','0%','42%'),value(T,'Shape','Bell','','0%','0%')])+foot(T,'',switch(T,'Follows level',False))
    def group(name,note,opts,on):
        return f'''<div style="display: flex; flex-direction: column; gap: 6px; padding: 10px 12px"><div style="font-size: 13px; font-weight: 600">{name}</div>{pills(T,opts,on,name)}<div style="font-size: 12px; color: {T['soft']}; line-height: 1.35">{note}</div></div>'''
    inner=group('Phase','Linear: every pitch equally late, and the curve exactly as drawn to the top.',['As filters','Linear'],'Linear')+group('Length','85 ms late. A narrow band is right from 250 Hz up; a wide one far lower.',['40 ms','85','170','340','680'],'85')+group('Bands that follow the level','The lowest two are linear too. The rest run as filters after.',['As filters','Two linear','Four linear'],'Two linear')+group('They hear ahead by','No latency is added for this.',['Nothing','5 ms','10 ms','20 ms'],'10 ms')
    return page(title,T,pic,sheet,extra=pop(T,'right: 96px',84,400,inner,'Phase and latency'))
def room_picture(post):
    global PH
    PH=196
    out=picture(post,1,label='Band 2',aria='The equaliser after the room: the sound of the room as columns, and three bands',seed=2.0)
    PH=250
    return out
def room(T,title):
    post=[dict(shape='low cut',hz=160),dict(shape='bell',hz=420,gain=-3,q=1.1),dict(shape='high shelf',hz=7000,gain=-5)]
    chip=lambda name,d,on: f'''<button aria-pressed="{"true" if on else "false"}" style="height: 44px; padding: 0 14px 0 10px; border: {"0" if on else "1px solid "+G["track"]}; border-radius: 22px; background: {G["ink"] if on else "transparent"}; color: {"#151518" if on else G["ink"]}; display: flex; align-items: center; gap: 8px; font-size: 13px; font-weight: 500"><svg aria-hidden="true" viewBox="0 0 44 20" style="width: 44px; height: 20px"><path d="{d}" fill="none" stroke="currentColor" stroke-width="1.6" stroke-linecap="round" stroke-linejoin="round"/></svg>{name}</button>'''
    pic=header('Kit Room','the kit\'s reverb')+f'''<div style="display: flex; align-items: center; gap: 8px">
<div style="font-size: 13px; color: {G['soft']}">Equaliser</div>
{chip('Before the room','M2 16C8 16 9 8 14 8H42',False)}
{chip('After the room','M2 17C7 17 8 9 13 9C20 9 19 12 26 12C32 12 33 15 42 15',True)}
<div style="flex-grow: 1"></div>
<div style="font-size: 12px; color: {G['soft']}">what goes into the room, and what comes out of it</div>
</div>'''+room_picture(post)
    sheet=row1(T,2,3)+grid4(T,[value(T,'Frequency','420','Hz','0%','44%'),value(T,'Gain','-3.0','dB','42%','8%'),value(T,'Width','1.1','Q','0%','40%'),value(T,'Shape','Bell','','0%','0%')])+foot(T,'The columns are the room alone. Press the equaliser\'s name again to go back to the room\'s own settings.',f'<button style="height: 44px; padding: 0 18px; border: 1px solid {T["edge"]}; border-radius: 22px; background: transparent; color: {T["ink"]}; font-size: 13px; font-weight: 500">Done</button>')
    return page(title,T,pic,sheet)
boards=[('Main.dc.html','The equaliser at rest',rest(DARK,'The equaliser at rest')),
 ('Held.dc.html','A band being dragged',held(DARK,'A band being dragged')),
 ('Cut.dc.html','A cut: slope in place of gain',cut(DARK,'A cut on the sides')),
 ('Level.dc.html','A band that follows the level',level(DARK,'A band that follows the level')),
 ('Light.dc.html','At rest, light theme',rest(LIGHT,'The equaliser at rest, light theme')),
 ('LevelLight.dc.html','Following the level, light theme',level(LIGHT,'A band that follows the level, light theme')),
 ('Phase.dc.html','The phase pill, open',phase(DARK,'Phase and latency')),
 ('Room.dc.html','Inside Kit Room: before and after the room',room(DARK,'The equaliser inside Kit Room')),
 ('Bands.dc.html','The band selector, open',bands_open(DARK,'The band selector, open')),
 ('Part.dc.html','The part selector, open',part_open(DARK,'The part selector, open'))]
bd={}; order=[]
for i,(f,t,html) in enumerate(boards):
    open(os.path.join(OUT,f),'w').write(html)
    bd[f]=dict(x=(i%3)*(W+80),y=(i//3)*(H+140),w=W,h=H,title=t,radius=24); order.append(f)
notes={
 'head':dict(x=0,y=-300,text='The equaliser\'s face',kind='title1',maxW=3*W+160),
 'n1':dict(x=0,y=4*(H+140)+0,w=560,text='Built from the agreed board (C: a visual equaliser): spectrum as dim columns, the curve in ink, bands as dots, purple only on what is being touched, four numbers on the sheet. What is new here is what the engine has that the board did not: up to 24 bands, cuts with slopes, parts, bands that follow the level, and linear phase.'),
 'n2':dict(x=640,y=4*(H+140)+0,w=560,text='Choosing a band: on the glass, with the two arrows, or from Band 3 of 5, which opens the list of every band. The part a band is on is one selector that shows the part as a picture: two discs for left and right, two rings crossed for mid and side, filled where the band works.'),
 'n3':dict(x=1280,y=4*(H+140)+0,w=560,text='Always four numbers for the shape: a bell has Frequency, Gain, Width; a cut has Frequency, Slope, Ring; a shelf has Frequency, Gain, Slope. The fourth is the Shape, as a menu. A band that follows the level has a second view, Level, with its five times and levels.'),
 'n4':dict(x=0,y=4*(H+140)+420,w=560,text='Following the level on the glass: faint line where the band was set, dotted where it goes at most, ink where it is now, and a stem from the dot for how far it has moved. No colour: it is not being touched.'),
 'n5':dict(x=640,y=4*(H+140)+420,w=560,text='Agreed on 4 December: the band selector, phase as a pill on the header that opens its own panel, and the equaliser taking over the glass and sheet inside Kit Room. Not drawn: the menu Shape opens, and the listen filter of a band that follows the level.'),
}
idx=dict(v=3,createdOnFiles=dict(v=1,at='2026-12-04T20:00:00Z'),title='Kit EQ: the equaliser\'s editor',launch=dict(view='canvas'),pages=[],boards=bd,order=order,notes=notes,designSystems=[])
json.dump(idx,open(os.path.join(OUT,'canvas.json'),'w'))
print('ok',len(boards))
