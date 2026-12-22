import json,hashlib,zipfile,random
A={}
def asset(b,ext):
    if isinstance(b,str): b=b.encode()
    h=hashlib.md5(b).hexdigest(); A[h+'.'+ext]=b; return h
def svg(body,w,h): return asset(f'<svg xmlns="http://www.w3.org/2000/svg" width="{w}" height="{h}" viewBox="0 0 {w} {h}">{body}</svg>','svg')
def cos(name,h,x,y): return dict(name=name,bitmapResolution=1,dataFormat='svg',assetId=h,md5ext=h+'.svg',rotationCenterX=x,rotationCenterY=y)
cat=cos('cat',svg('<rect x="2" y="2" width="56" height="36" rx="8" fill="#ff8800" stroke="#222" stroke-width="3"/><circle cx="44" cy="14" r="6" fill="#3366ff"/>',60,40),30,20)
star=cos('star',svg('<polygon points="25,2 32,18 48,18 35,28 40,46 25,35 10,46 15,28 2,18 18,18" fill="#ffdd00" stroke="#553300" stroke-width="2"/>',50,48),25,24)
wall=cos('wall',svg('<rect width="40" height="120" fill="#22aa44"/>',40,120),20,60)
bg1=cos('sky',svg('<rect width="480" height="360" fill="#cfe8ff"/>',480,360),240,180)
bg2=cos('night',svg('<rect width="480" height="360" fill="#101a40"/><circle cx="380" cy="70" r="30" fill="#ffffcc"/>',480,360),240,180)
class T:
    def __init__(s,name,costumes,**k):
        s.b={}; s.n=0; s.y=0
        s.d=dict(isStage=False,name=name,variables={},lists={},broadcasts={},blocks=s.b,comments={},currentCostume=0,costumes=costumes,sounds=[],volume=100,visible=True,x=0,y=0,size=100,direction=90,draggable=False,rotationStyle='all around',layerOrder=1); s.d.update(k)
    def id(s): s.n+=1; return f"{s.d['name']}{s.n}"
    def val(s,v,parent):
        if isinstance(v,B): i=s.block(v,parent); return [2,i] if v.bool else [3,i,[10,'']]
        if isinstance(v,V): return [3,[12 if v.k=='v' else 13,v.n,v.k+v.n],[10,'']]
        if isinstance(v,Bc): return [1,[11,v.n,'b'+v.n]]
        if isinstance(v,Sh): i=s.id(); s.b[i]=dict(opcode=v.op,next=None,parent=parent,inputs={},fields={v.f:[v.v,None]},shadow=True,topLevel=False); return [1,i]
        if isinstance(v,str) and v.startswith('#') and len(v)==7: return [1,[9,v]]
        return [1,[10,str(v)]]
    def block(s,b,parent,nxt=None):
        i=s.id(); o=dict(opcode=b.op,next=nxt,parent=parent,inputs={},fields={},shadow=False,topLevel=False); s.b[i]=o
        if b.m: o['mutation']=b.m
        for k,v in b.i.items():
            if isinstance(v,list): 
                f=s.stack(v,i)
                if f: o['inputs'][k]=[2,f]
            else: o['inputs'][k]=s.val(v,i)
        for k,v in b.f.items(): o['fields'][k]=v if isinstance(v,list) else [v,None]
        if b.proto:
            p=s.id(); s.b[p]=dict(opcode='procedures_prototype',next=None,parent=i,inputs={},fields={},shadow=True,topLevel=False,mutation=b.proto); o['inputs']['custom_block']=[1,p]
        return i
    def stack(s,l,parent=None):
        ids=[]; 
        for b in l:
            i=s.block(b,ids[-1] if ids else parent)
            if ids: s.b[ids[-1]]['next']=i
            ids.append(i)
        return ids[0] if ids else None
    def script(s,*l):
        i=s.stack(list(l)); s.b[i].update(topLevel=True,parent=None,x=0,y=s.y); s.y+=300
class B:
    def __init__(s,op,i=None,f=None,bool=False,m=None,proto=None): s.op=op; s.i=i or {}; s.f=f or {}; s.bool=bool; s.m=m; s.proto=proto
class V:
    def __init__(s,n,k='v'): s.n=n; s.k=k
class Bc:
    def __init__(s,n): s.n=n
class Sh:
    def __init__(s,op,f,v): s.op=op; s.f=f; s.v=v
flag=lambda:B('event_whenflagclicked'); on=lambda m:B('event_whenbroadcastreceived',f={'BROADCAST_OPTION':[m,'b'+m]})
send=lambda m:B('event_broadcast',{'BROADCAST_INPUT':Bc(m)}); sendw=lambda m:B('event_broadcastandwait',{'BROADCAST_INPUT':Bc(m)})
lf=lambda l:{'LIST':[l,'l'+l]}; vf=lambda v:{'VARIABLE':[v,'v'+v]}
add=lambda x,l='r':B('data_addtolist',{'ITEM':x},lf(l)); setv=lambda v,x:B('data_setvariableto',{'VALUE':x},vf(v)); chg=lambda v,x:B('data_changevariableby',{'VALUE':x},vf(v))
wait=lambda t:B('control_wait',{'DURATION':t}); xy=lambda x,y:B('motion_gotoxy',{'X':x,'Y':y}); say=lambda m,op='looks_say':B(op,{'MESSAGE':m})
op2=lambda o,a,b,x='NUM1',y='NUM2',bl=False:B('operator_'+o,{x:a,y:b},bool=bl)
cmpb=lambda o,a,b:op2(o,a,b,'OPERAND1','OPERAND2',True); math=lambda o,a:B('operator_mathop',{'NUM':a},{'OPERATOR':o})
rep=lambda n,*b:B('control_repeat',{'TIMES':n,'SUBSTACK':list(b)}); iff=lambda c,*b:B('control_if',{'CONDITION':c,'SUBSTACK':list(b)})
def ife(c,a,b): return B('control_if_else',{'CONDITION':c,'SUBSTACK':a,'SUBSTACK2':b})
tag=lambda t,x:add(B('operator_join',{'STRING1':t+' = ','STRING2':x}))
pencol=lambda c:B('pen_setPenColorToColor',{'COLOR':c}); penp=lambda p,v,o='pen_setPenColorParamTo':B(o,{'COLOR_PARAM':Sh('pen_menu_colorParam','colorParam',p),'VALUE':v})
eff=lambda e,v:B('looks_seteffectto',{'VALUE':v},{'EFFECT':e}); cost=lambda c:B('looks_switchcostumeto',{'COSTUME':Sh('looks_costume','COSTUME',c)})
me=lambda o:B(o)
import sys
# ---------- values ----------
S=T('Stage',[bg1,bg2],isStage=True,layerOrder=0,tempo=60,videoTransparency=50,videoState='on',textToSpeechLanguage=None)
for v,x in dict(n=0,a='hello',score=12.5,done=0,longname=3.14159265358979,sl=40).items(): S.d['variables']['v'+v]=[v,x]
S.d['lists']={'lr':['r',[]],'lq':['q',['apple','Banana','10',7,'','1e3',True]],'le':['e',[]],'lone':['one',['a','b','c']]}
S.d['broadcasts']={'b'+m:m for m in ['values','motion','draw','clones','late','ask','again','fx']}
S.script(B('event_whenbackdropswitchesto',f={'BACKDROP':'night'}),tag('backdrop hat',B('looks_backdropnumbername',f={'NUMBER_NAME':'name'})))
c=T('Calc',[cat],x=-150,y=100,visible=False,layerOrder=1)
odd=['','  ',' 5 ','0x1F','0b101','1e400','-1e400','Infinity','-Infinity','NaN','abc','true','007','-0','.5','5.','1,5','١','1e-7','123456789012345678901','0.1','null','+3','1_000','0o17','\u00a05']
row=[]
for x in odd:
    row+= [tag('add '+x,op2('add',x,1)),tag('mul '+x,op2('multiply',x,2)),tag('lt '+x,cmpb('lt',x,3)),tag('eq '+x,cmpb('equals',x,0)),tag('gt '+x,cmpb('gt',x,'abc')),tag('rnd '+x,B('operator_round',{'NUM':x})),tag('item '+x,B('data_itemoflist',{'INDEX':x},lf('q')))]
nums=['7','-7','7.5','-7.5','0','2','-2.5','1e21','1e-7','0.1','100000000000000000000','90','30','1','-1','1000']
for x in nums:
    row+=[tag(m+' '+x,math(m,x)) for m in ['abs','floor','ceiling','sqrt','sin','cos','tan','asin','acos','atan','ln','log','e ^','10 ^']]
    row+=[tag('mod '+x+' '+y,op2('mod',x,y)) for y in ['3','-3','0','0.5']]+[tag('div '+x+' '+y,op2('divide',x,y)) for y in ['3','-3','0','7']]+[tag('round '+x,B('operator_round',{'NUM':x})),tag('sum '+x,op2('add',x,'0.2'))]
let=lambda i,s:B('operator_letter_of',{'LETTER':i,'STRING':s})
row+=[tag('letter',let(i,'héllo 😀 wörld')) for i in ['1','2','0','-1','7','8','9','1.9','99','abc']]+[tag('len',B('operator_length',{'STRING':x})) for x in ['','héllo','😀','a b ']]
row+=[tag('contains',B('operator_contains',{'STRING1':a,'STRING2':b},bool=True)) for a,b in [('Apple','p'),('Apple','P'),('Apple',''),('','a'),('ÄÖ','äö'),('straße','SS')]]
row+=[tag('strcmp '+a+' '+b,cmpb(o,a,b)) for o in ['lt','gt','equals'] for a,b in [('a','B'),('A','a'),('10','9'),('10','9a'),('é','z'),('',' '),('Infinity','1e999'),('true','1'),('1.0','1'),('0','false')]]
row+=[tag('bool join',B('operator_not',{'OPERAND':cmpb('gt',1,2)},bool=True)),tag('empty not',B('operator_not',{},bool=True)),tag('empty and',B('operator_and',{},bool=True)),tag('true+true',op2('add',cmpb('lt',1,2),cmpb('lt',1,2)))]
item=lambda i,l='q':B('data_itemoflist',{'INDEX':i},lf(l))
row+=[tag('itm',item(i)) for i in ['last','random0','all','1','7','8','2.7','LAST','first']]+[tag('num',B('data_itemnumoflist',{'ITEM':x},lf('q'))) for x in ['APPLE','10.0','1000','true','','zzz']]+[tag('has',B('data_listcontainsitem',{'ITEM':x},lf('q'),bool=True)) for x in ['banana','7.0','x']]
row+=[tag('whole',V('q','l')),tag('letters',V('one','l')),tag('emptylist',V('e','l'))]
row+=[B('data_insertatlist',{'ITEM':'ins','INDEX':'1'},lf('q')),B('data_insertatlist',{'ITEM':'end','INDEX':'last'},lf('q')),B('data_insertatlist',{'ITEM':'no','INDEX':'99'},lf('q')),B('data_deleteoflist',{'INDEX':'last'},lf('q')),B('data_deleteoflist',{'INDEX':'3'},lf('q')),B('data_deleteoflist',{'INDEX':'0'},lf('q')),B('data_replaceitemoflist',{'INDEX':'2','ITEM':'rep'},lf('q')),B('data_replaceitemoflist',{'INDEX':'50','ITEM':'rep'},lf('q')),tag('q now',V('q','l')),tag('len',B('data_lengthoflist',f=lf('q')))]
row+=[setv('n','abc'),chg('n',2),tag('n',V('n')),setv('n','0.1'),chg('n','0.2'),tag('n',V('n'))]
c.script(flag(),B('data_deletealloflist',f=lf('r')),setv('done',0),sendw('values'),tag('order','after values'),sendw('motion'),sendw('clones'),sendw('fx'),send('draw'),wait(.5),send('ask'))
c.script(on('values'),*row)
# ---------- procedures ----------
def mut(code,names,warp,defs): 
    ids=[f'arg{n}' for n in names]
    return dict(tagName='mutation',children=[],proccode=code,argumentids=json.dumps(ids),argumentnames=json.dumps(names),argumentdefaults=json.dumps(defs),warp=str(warp).lower()),dict(tagName='mutation',children=[],proccode=code,argumentids=json.dumps(ids),warp=str(warp).lower())
arg=lambda n:B('argument_reporter_string_number',f={'VALUE':n}); argb=lambda n:B('argument_reporter_boolean',f={'VALUE':n},bool=True)
p1,c1=mut('fact %s',['k'],True,['']); p2,c2=mut('flag %b %s',['b','t'],False,['false','']); p3,c3=mut('slow %s',['k'],False,[''])
call=lambda m,**k:B('procedures_call',{'arg'+a:v for a,v in k.items()},m=m)
c.script(B('procedures_definition',proto=p1),iff(cmpb('gt',arg('k'),1),setv('n',op2('multiply',V('n'),arg('k'))),call(c1,k=op2('subtract',arg('k'),1)),tag('back',arg('k'))))
c.script(B('procedures_definition',proto=p2),ife(argb('b'),[tag('yes',arg('t'))],[tag('no',arg('t'))]),tag('bool arg',argb('b')))
c.script(B('procedures_definition',proto=p3),rep(3,tag('slow',arg('k')),wait(0)),B('control_stop',f={'STOP_OPTION':'this script'},m=dict(tagName='mutation',children=[],hasnext='false')))
c.script(on('values'),wait(.1),setv('n',1),call(c1,k=6),tag('fact',V('n')),call(c2,b=cmpb('lt',1,2),t='x'),call(c2,t='empty'),call(c3,k='A'),tag('after','slow'),tag('outside arg',arg('k')))
c.script(on('values'),wait(.1),rep(3,tag('other','B'),wait(0)))
c.script(on('values'),B('control_for_each',{'VALUE':3,'SUBSTACK':[tag('each',V('n'))]},vf('n')),B('control_while',{'CONDITION':cmpb('lt',V('n'),5),'SUBSTACK':[chg('n',1)]}),tag('while',V('n')))
# ---------- motion ----------
m=T('Mover',[cat,star],x=0,y=0,layerOrder=2)
pos=lambda t:tag(t,B('operator_join',{'STRING1':B('operator_join',{'STRING1':me('motion_xposition'),'STRING2':' '}),'STRING2':B('operator_join',{'STRING1':me('motion_yposition'),'STRING2':B('operator_join',{'STRING1':' d','STRING2':me('motion_direction')})})}))
dirr=lambda d:B('motion_pointindirection',{'DIRECTION':d}); mv=lambda n:B('motion_movesteps',{'STEPS':n}); size=lambda n:B('looks_setsizeto',{'SIZE':n})
touch=lambda o:B('sensing_touchingobject',{'TOUCHINGOBJECTMENU':Sh('sensing_touchingobjectmenu','TOUCHINGOBJECTMENU',o)},bool=True); tcol=lambda c:B('sensing_touchingcolor',{'COLOR':c},bool=True)
of=lambda p,o:B('sensing_of',{'OBJECT':Sh('sensing_of_object_menu','OBJECT',o)},{'PROPERTY':p})
mo=[xy(0,0),dirr(45),mv(100),pos('move'),dirr(450),pos('450'),dirr(-200),pos('-200'),B('motion_turnright',{'DEGREES':500}),pos('turn'),xy(5000,-5000),pos('fence'),xy('abc',10),pos('abc'),size(300),xy(400,0),pos('big fence'),size(1),tag('size',me('looks_size')),size(99999),tag('size',me('looks_size')),size(100),xy(200,120),dirr(30)]
mo+=[rep(25,mv(23.5),B('motion_ifonedgebounce'),pos('bounce'))]
mo+=[xy(-100,0),dirr(90),B('motion_pointtowards',{'TOWARDS':Sh('motion_pointtowards_menu','TOWARDS','Wall')}),pos('point'),tag('dist',B('sensing_distanceto',{'DISTANCETOMENU':Sh('sensing_distancetomenu','DISTANCETOMENU','Wall')})),dirr(90),tag('touch wall',touch('Wall')),tag('touch none',touch('Nobody')),B('motion_goto',{'TO':Sh('motion_goto_menu','TO','Wall')}),pos('goto'),tag('touch wall',touch('Wall')),tag('touch green',tcol('#22aa44')),tag('touch red',tcol('#ff0000')),tag('color touch',B('sensing_coloristouchingcolor',{'COLOR':'#ff8800','COLOR2':'#22aa44'},bool=True))]
mo+=[xy(x,60) for x in ()]
for x in range(40,110,7): mo+=[xy(x,20),tag(f'near {x}',touch('Wall')),tag(f'nearc {x}',tcol('#22aa44'))]
mo+=[xy(228,0),tag('edge',touch('_edge_')),xy(180,0),tag('edge',touch('_edge_')),B('motion_setrotationstyle',f={'STYLE':'left-right'}),dirr(-90),tag('lr green',tcol('#22aa44')),B('motion_setrotationstyle',f={'STYLE':'all around'}),dirr(90)]
mo+=[tag('of',of(p,'Wall')) for p in ['x position','direction','costume name','costume #','size','volume','mine','nothing']]+[tag('of stage',of(p,'_stage_')) for p in ['backdrop #','backdrop name','score','volume']]
mo+=[xy(-200,-100),B('motion_glidesecstoxy',{'SECS':.5,'X':100,'Y':50}),pos('glide'),cost('star'),tag('cost',B('looks_costumenumbername',f={'NUMBER_NAME':'number'})),B('looks_nextcostume'),tag('cost',B('looks_costumenumbername',f={'NUMBER_NAME':'name'})),cost('2'),tag('cost',B('looks_costumenumbername',f={'NUMBER_NAME':'name'})),cost('next costume'),tag('cost',B('looks_costumenumbername',f={'NUMBER_NAME':'name'})),cost('nope'),tag('cost',B('looks_costumenumbername',f={'NUMBER_NAME':'name'}))]
m.script(on('motion'),*mo)
w=T('Wall',[wall],x=120,y=0,layerOrder=3); w.d['variables']={'vmine':['mine','my own']}
# ---------- effects, layers and pen ----------
def fx(t,e,v,x,y): return [cost('star'),B('looks_cleargraphiceffects'),eff(e,v),xy(x,y),B('pen_stamp')]
m.script(on('fx'),size(120),*sum([fx(0,e,v,-200+i*62,j) for j,(vs) in ((-60,(40,-120,60,40,30,50,40)),(-130,(150,300,-300,150,80,-50,80))) for i,(e,v) in enumerate(zip(['COLOR','FISHEYE','WHIRL','PIXELATE','MOSAIC','BRIGHTNESS','GHOST'],vs))],[]),B('looks_cleargraphiceffects'),size(100),xy(100,60),B('looks_gotofrontback',f={'FRONT_BACK':'back'}))
p=T('Pencil',[star],visible=False,layerOrder=4)
line=lambda a,b,c,d:[B('pen_penUp'),xy(a,b),B('pen_penDown'),xy(c,d),B('pen_penUp')]; ps=lambda n:B('pen_setPenSizeTo',{'SIZE':n})
dr=[pencol('#cc0044'),ps(1)]+line(-230,170,-100,170)+[ps(8)]+line(-230,150,-100,140)+[ps(30)]+line(-60,150,-60,150)+[penp('transparency',50),pencol('#0000ff'),penp('transparency',60)]+line(-90,150,20,150)+[ps(5),penp('transparency',0),penp('color',0),penp('saturation',100),penp('brightness',100),xy(-230,100),B('pen_penDown')]
dr+=[rep(30,B('motion_changexby',{'DX':8}),B('motion_changeyby',{'DY':2}),penp('color',3.3,'pen_changePenColorParamBy'),B('pen_changePenSizeBy',{'SIZE':.4})),B('pen_penUp'),B('pen_setPenHueToNumber',{'HUE':120}),B('pen_setPenShadeToNumber',{'SHADE':30}),ps(10)]+line(30,150,90,160)+[B('pen_changePenHueBy',{'HUE':20}),B('pen_changePenShadeBy',{'SHADE':40})]+line(100,150,160,160)
p.script(on('draw'),*dr)
# ---------- clones ----------
k=T('Copy',[cat],x=0,y=-20,size=60,layerOrder=5); k.d['variables']={'vid':['id',0],'vown':['own','p']}
k.script(on('clones'),B('looks_hide'),setv('id',0),rep(5,chg('id',1),B('control_create_clone_of',{'CLONE_OPTION':Sh('control_create_clone_of_menu','CLONE_OPTION','_myself_')})),wait(.3),tag('orig id',V('id')),tag('touch clone',touch('Mover')))
k.script(B('control_start_as_clone'),xy(op2('add',-230,op2('multiply',V('id'),30)),40),B('looks_show'),tag('clone',V('id')),iff(cmpb('equals',V('id'),3),B('control_delete_this_clone')),tag('alive',V('id')),wait(.1),iff(cmpb('equals',V('id'),4),say('Clone four says hi! This is a longer line that has to wrap.')),iff(cmpb('equals',V('id'),1),say('Hmm...','looks_think')))
k.script(on('ask'),iff(cmpb('equals',V('id'),5),tag('stop',B('sensing_answer'))))
# ---------- ask, stop, timers, keys ----------
stop=lambda o:B('control_stop',f={'STOP_OPTION':o},m=dict(tagName='mutation',children=[],hasnext='true' if o.startswith('other') else 'false'))
w.script(on('ask'),B('looks_switchbackdropto',{'BACKDROP':Sh('looks_backdrops','BACKDROP','night')}),B('sensing_askandwait',{'QUESTION':'What is your name?'}),tag('answer',B('sensing_answer')),stop('other scripts in sprite'),tag('after','stop'),say(B('operator_join',{'STRING1':'Hello ','STRING2':B('sensing_answer')})),setv('done',1),wait(2),send('again'))
w.script(on('ask'),wait(.05),B('control_forever',{'SUBSTACK':[chg('score',1)]}))
w.script(B('event_whenkeypressed',f={'KEY_OPTION':'space'}),tag('key','space'),tag('down',B('sensing_keypressed',{'KEY_OPTION':Sh('sensing_keyoptions','KEY_OPTION','space')},bool=True)))
w.script(B('event_whenkeypressed',f={'KEY_OPTION':'any'}),tag('key','any'))
w.script(B('event_whenthisspriteclicked'),tag('clicked','wall'),tag('mx',me('sensing_mousex')),tag('my',me('sensing_mousey')),tag('mouse down',B('sensing_mousedown',bool=True)),tag('touch mouse',touch('_mouse_')),B('sensing_setdragmode',f={'DRAG_MODE':'draggable'}))
S.script(B('event_whenstageclicked'),tag('clicked','stage'))
m.script(B('event_whenthisspriteclicked'),tag('clicked','mover'),pos('mover'),B('motion_goto',{'TO':Sh('motion_goto_menu','TO','_mouse_')}),pos('mover'))
mu=lambda o,**k:B('music_'+o,k)
p.script(on('again'),B('sensing_resettimer'),mu('setTempo',TEMPO=120),mu('changeTempo',TEMPO=30),tag('tempo',mu('getTempo')),mu('playDrumForBeats',DRUM=Sh('music_menu_DRUM','DRUM','3'),BEATS=.5),tag('t',math('floor',op2('multiply',me('sensing_timer'),20))),mu('setInstrument',INSTRUMENT=Sh('music_menu_INSTRUMENT','INSTRUMENT','4')),rep(3,mu('playNoteForBeats',NOTE=60,BEATS=1)),tag('t',math('floor',op2('multiply',me('sensing_timer'),20))),mu('restForBeats',BEATS=.25),tag('t',math('floor',op2('multiply',me('sensing_timer'),20))),B('looks_sayforsecs',{'MESSAGE':1/3,'SECS':.4}),tag('t',math('floor',op2('multiply',me('sensing_timer'),20))),say('Pencil speaks'),B('looks_show'),B('motion_pointtowards',{'TOWARDS':Sh('motion_pointtowards_menu','TOWARDS','_mouse_')}),tag('dirm',me('motion_direction')),B('control_stop',f={'STOP_OPTION':'all'},m=dict(tagName='mutation',children=[],hasnext='false')))
ts=[S,c,m,w,p,k]
mon=lambda id,mode,op,params,val,x,y,**k:dict(id=id,mode=mode,opcode=op,params=params,spriteName=None,value=val,width=k.pop('w',0),height=k.pop('h',0),x=x,y=y,visible=True,**k)
mons=[mon('va','default','data_variable',{'VARIABLE':'a'},'hello',5,5,sliderMin=0,sliderMax=100,isDiscrete=True),mon('vscore','large','data_variable',{'VARIABLE':'score'},12.5,5,35,sliderMin=0,sliderMax=100,isDiscrete=True),mon('vsl','slider','data_variable',{'VARIABLE':'sl'},40,5,70,sliderMin=0,sliderMax=100,isDiscrete=True),mon('vlongname','default','data_variable',{'VARIABLE':'longname'},3.14,5,120,sliderMin=0,sliderMax=100,isDiscrete=True),mon('lq','list','data_listcontents',{'LIST':'q'},[],370,5,w=105,h=150)]
json.dump(dict(targets=[t.d for t in ts],monitors=mons,extensions=['pen','music'],meta=dict(semver='3.0.0',vm='5.0.299',agent='')),open('p.json','w'))
with zipfile.ZipFile('g.sb3','w',zipfile.ZIP_DEFLATED) as z:
    z.write('p.json','project.json')
    for n,b in A.items(): z.writestr(n,b)
print(sum(len(t.b) for t in ts),'blocks')
