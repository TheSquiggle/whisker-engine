import sys
A,B=sys.argv[1:3]
def num(x):
    try: return float(x)
    except: return None
def same(a,b):
    if a==b: return True
    x,y=num(a),num(b)
    return x is not None and y is not None and abs(x-y)<1e-6*max(1,abs(x))
for f in sys.argv[3:]:
    if f[0]=='v':
        rd=lambda p:dict(l.rstrip('\n').split('\t',1) for l in open(p+'/'+f,encoding='utf8') if '\t' in l)
        a,b=rd(A),rd(B); d=[]
        for k in b:
            if k not in a: d.append((k,'missing')); continue
            x,y=a[k].split('\1'),b[k].split('\1')
            if len(x)!=len(y) or not all(same(p,q) for p,q in zip(x,y)):
                i=next((i for i,(p,q) in enumerate(zip(x,y)) if not same(p,q)),-1)
                d.append((k,len(x),len(y),i,x[i][:30],y[i][:30]))
        print(f,len(b),'variables, different:',d[:25])
    else:
        a,b=[open(p+'/'+f,encoding='utf8').read().split('\n') for p in(A,B)]
        print(f,len(a),len(b)); n=0
        for p,q in zip(a,b):
            u,v=p.split('\t'),q.split('\t')
            if u[:2]!=v[:2] or not all(same(i,j) for i,j in zip(u[2:6],v[2:6])):
                n+=1
                if n<6: print('  ',u,'\n  ',v)
        print('   different',n)
