import sys,json,subprocess,io,os
from PIL import Image
from concurrent.futures import ThreadPoolExecutor
import os; O=os.path.join(os.path.dirname(os.path.abspath(__file__)),'..','assets','out',''); C=json.load(open(O+'costumes.json'))['costumes']
def show(items,out,cell=(300,240),cols=6,bg=(120,120,135)):
    def r(c): return Image.open(io.BytesIO(subprocess.run(['rsvg-convert','-z',str(min(cell[0]/c['w'],cell[1]/c['h'],4)),O+c['file']],capture_output=True).stdout)).convert('RGBA')
    with ThreadPoolExecutor(4) as p: ims=list(p.map(r,items))
    im=Image.new('RGB',(cols*cell[0],-(-len(items)//cols)*cell[1]),bg)
    for i,q in enumerate(ims): im.paste(q,(i%cols*cell[0],i//cols*cell[1]),q)
    im.save(out)
if __name__=='__main__':
    it=[]
    for a in sys.argv[2:]:
        s,_,f=a.partition(':'); import re; it+=[c for c in C[s] if re.search(f,c['name'])]
    show(it,sys.argv[1])
