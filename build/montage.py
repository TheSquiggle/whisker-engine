import json,sys
from PIL import Image
D=json.load(open('costumes.json'))['costumes']
W=1500;x=y=h=0;im=Image.new('RGB',(W,1500),(110,120,130))
pick=[('bf',['idle 1','singLEFT 2','singUP 2','singDOWN 2','singRIGHT 2','singLEFTmiss 3','hey 3','firstDeath 1','deathLoop 1','icon 1','icon 2']),('dad',['idle 1','singLEFT 3','singUP 3','icon 2']),('gf',['danceLeft 1','danceRight 9','cheer 3','drop70 3','singLEFT 3']),('Splashes',['splash left 1 3','cover down 1','end up 3']),('Strums',['static left 1','press down 1','confirm up 1']),('Notes',['note left','hold32 left','hold8 left','tail left']),('Ratings',['sick','awful','num 3']),('Title',['logo 1','gf 3']),('MainMenu',['storymode idle 1','credits selected 1']),('Story',['dad 1','bf 1','gf 1','leftIdle','difficulty hard']),('Countdown',['go'])]
for s,ns in pick:
  for n in ns:
    c=next(c for c in D[s] if c['name']==n); i=Image.open(c['file'])
    if x+i.width>W: x=0;y+=h+4;h=0
    im.paste(i,(x,y),i); im.paste((255,0,0),(max(0,int(x+c['cx'])-3),max(0,int(y+c['cy'])-3),int(x+c['cx'])+3,int(y+c['cy'])+3)); x+=i.width+4;h=max(h,i.height)
im.crop((0,0,W,min(1500,y+h))).save('/tmp/v/m.png')
