"""slate: the small text language this engine's Scratch scripts are written in.

It turns readable text into real Scratch 3 blocks, *including the comments*:

    ## text        above a script  -> a comment stuck to that script's hat block
    ## text        above a block   -> a comment stuck to that block
    # text         a note for people reading this file only

One statement per line, bodies are indented, ':' ends a header.

  hats     when flag: | when bc "name": | when clone: | when key "a":
           proc name "label %s and %b"(a, b) warp:
  vars     global x = 1 | local my.x = 1 | glist a.b = [1, 2] | llist my.l
           x = expr | x += expr | x -= expr
  lists    L[i] = v | L.add(v) | L.clear() | L.del(i) | L.ins(i, v)
           L[i]  len(L)  has(L, v)  find(L, v)  all(L)
  calls    name(a, b)
  layout   section "Title" "text"   starts a new column with a big banner comment
"""
import json, re, hashlib

TOK = re.compile(r'\s*(?:(\d+\.\d+|\.\d+|\d+)|("(?:[^"\\]|\\.)*")|(\$?[A-Za-z_][A-Za-z_0-9]*(?:\.[A-Za-z_0-9]+)*)|(==|!=|<=|>=|[-+*/%()<>=,\[\]]))')
MATH = {'abs': 'abs', 'floor': 'floor', 'ceil': 'ceiling', 'sqrt': 'sqrt', 'sin': 'sin', 'cos': 'cos', 'tan': 'tan',
        'asin': 'asin', 'acos': 'acos', 'atan': 'atan', 'ln': 'ln', 'log': 'log', 'exp': 'e ^', 'pow10': '10 ^'}
BOOLOPS = {'operator_and', 'operator_or', 'operator_not', 'operator_equals', 'operator_gt', 'operator_lt', 'operator_contains',
           'data_listcontainsitem', 'sensing_keypressed', 'sensing_mousedown', 'argument_reporter_boolean'}
# reporters without arguments
NULLARY = {'timer': 'sensing_timer', 'mousex': 'sensing_mousex', 'mousey': 'sensing_mousey', 'mousedown': 'sensing_mousedown',
           'days': 'sensing_dayssince2000', 'xpos': 'motion_xposition', 'ypos': 'motion_yposition', 'direction': 'motion_direction',
           'size': 'looks_size', 'volume': 'sound_volume', 'answer': 'sensing_answer'}
# simple statements: word -> (opcode, [(input, primitive type)])
NUM, POS, INT, ANG, TXT = 4, 5, 7, 8, 10
SIMPLE = {'wait': ('control_wait', [('DURATION', POS)]), 'goto': ('motion_gotoxy', [('X', NUM), ('Y', NUM)]),
          'setx': ('motion_setx', [('X', NUM)]), 'sety': ('motion_sety', [('Y', NUM)]),
          'changex': ('motion_changexby', [('DX', NUM)]), 'changey': ('motion_changeyby', [('DY', NUM)]),
          'point': ('motion_pointindirection', [('DIRECTION', ANG)]), 'setsize': ('looks_setsizeto', [('SIZE', NUM)]),
          'vol': ('sound_setvolumeto', [('VOLUME', NUM)]), 'ask': ('sensing_askandwait', [('QUESTION', TXT)]),
          'pensize': ('pen_setPenSizeTo', [('SIZE', POS)])}
PLAIN = {'show': 'looks_show', 'hide': 'looks_hide', 'cleareffects': 'looks_cleargraphiceffects', 'delclone': 'control_delete_this_clone',
         'stopsounds': 'sound_stopallsounds', 'erase': 'pen_clear', 'stamp': 'pen_stamp', 'pendown': 'pen_penDown', 'penup': 'pen_penUp',
         'nextcostume': 'looks_nextcostume'}
MENU = {'costume': ('looks_switchcostumeto', 'COSTUME', 'looks_costume', 'COSTUME'),
        'backdrop': ('looks_switchbackdropto', 'BACKDROP', 'looks_backdrops', 'BACKDROP'),
        'play': ('sound_play', 'SOUND_MENU', 'sound_sounds_menu', 'SOUND_MENU')}


class Var(str): pass
class Str(str): pass


def tokenize(s):
    out, p = [], 0
    s = s.rstrip()
    while p < len(s):
        m = TOK.match(s, p)
        if not m: raise SyntaxError('bad token at: ' + s[p:])
        p = m.end()
        n, st, nm, op = m.groups()
        out.append(('num', n) if n is not None else ('str', json.loads(st)) if st is not None else ('name', nm) if nm else ('op', op))
    return out


def uid(*parts):
    """Stable ids: the same name always gets the same id, so sprites can move between projects."""
    n = int(hashlib.md5('\x00'.join(map(str, parts)).encode()).hexdigest(), 16); i = ''
    while len(i) < 5: n, r = divmod(n, 62); i += ABC[r]                  # short, because every use of a variable writes down its id
    assert UIDS.setdefault(i, parts) == parts, ('two things have the same id', parts, UIDS[i])
    return i


UIDS = {}


ABC = '0123456789abcdefghijklmnopqrstuvwxyzABCDEFGHIJKLMNOPQRSTUVWXYZ'
def short(n):
    """Blocks and comments only need an id that is unique inside their sprite. Short ones make the project a lot smaller."""
    s = ''
    while True:
        s = ABC[n % 62] + s; n //= 62
        if not n: return s


class Project:
    def __init__(self):
        self.stage = self._target('Stage', True)
        self.targets = [self.stage]
        self.globals, self.glists, self.casts = {}, {}, {}
        self.used_v, self.used_l, self.sent, self.heard = set(), set(), {}, {}

    def _target(self, name, stage=False):
        t = dict(isStage=stage, name=name, variables={}, lists={}, broadcasts={}, blocks={}, comments={}, currentCostume=0,
                 costumes=[], sounds=[], volume=100, layerOrder=0)
        if stage: t.update(tempo=60, videoTransparency=50, videoState='on', textToSpeechLanguage=None)
        else: t.update(visible=False, x=0, y=0, size=100, direction=90, draggable=False, rotationStyle='all around')
        return t

    def sprite(self, name, **kw):
        t = self._target(name)
        t['layerOrder'] = len(self.targets)
        t.update(kw)
        self.targets.append(t)
        return t

    def cast(self, name):
        i = uid('broadcast', name)
        self.stage['broadcasts'][i] = name
        return i

    def add_global(self, name, value=0):
        if name in self.globals or name in self.glists: raise SyntaxError('global declared twice: ' + name)
        i = uid('var', name)
        self.globals[name] = i
        self.stage['variables'][i] = [name, value]

    def add_glist(self, name, items=()):
        if name in self.globals or name in self.glists: raise SyntaxError('global declared twice: ' + name)
        i = uid('list', name)
        self.glists[name] = i
        self.stage['lists'][i] = [name, list(items)]


class Compiler:
    def __init__(self, P, t, src, tag=''):
        self.P, self.t, self.b, self.tag = P, t, t['blocks'], tag
        self.n = len(self.b)
        self.lvars = {v[0]: k for k, v in t['variables'].items()} if not t['isStage'] else {}
        self.llists = {v[0]: k for k, v in t['lists'].items()} if not t['isStage'] else {}
        self.procs, self.args, self.used_procs = {}, {}, set()
        self.sections = []   # (title, text, [top block ids])
        self.src = src
        self.used_locals = set()

    # ---------------------------------------------------------------- blocks
    def new(self, op, parent, shadow=False, top=False):
        self.n += 1
        i = 'b' + short(self.n)
        self.b[i] = dict(opcode=op, next=None, parent=parent, inputs={}, fields={}, shadow=shadow, topLevel=top)
        return i

    def comment(self, block, text, minimized):
        i = 'c' + short(len(self.t['comments']))
        lines = sum(max(1, -(-len(l) // 44)) for l in text.split('\n'))
        self.t['comments'][i] = dict(blockId=block, x=0, y=0, width=380, height=max(80, 52 + 22 * lines), minimized=minimized, text=text)
        if block: self.b[block]['comment'] = i
        return i

    def var_id(self, name):
        if name in self.lvars: self.used_locals.add(name); return self.lvars[name]
        if name in self.P.globals: self.P.used_v.add(name); return self.P.globals[name]
        raise SyntaxError(f'undeclared variable {name}')

    def list_id(self, name):
        if name in self.llists: self.used_locals.add(name); return self.llists[name]
        if name in self.P.glists: self.P.used_l.add(name); return self.P.glists[name]
        raise SyntaxError(f'undeclared list {name}')

    def put(self, i, key, e, prim=TXT):
        """Plug expression e into input `key` of block i."""
        if isinstance(e, Var): self.b[i]['inputs'][key] = [3, [12, str(e), self.var_id(e)], [prim, '']]
        elif isinstance(e, str): self.b[i]['inputs'][key] = [1, [prim, str(e)]]
        else:
            r = self.build(e, i)
            self.b[i]['inputs'][key] = [3, r, [prim, '']]

    def put_bool(self, i, key, e):
        if not isinstance(e, tuple) or e[0] not in BOOLOPS: raise SyntaxError(f'expected a condition, got {e}')
        self.b[i]['inputs'][key] = [2, self.build(e, i)]

    def build(self, e, parent):
        op = e[0]
        i = self.new(op, parent)
        for k, v, kind in e[1]:
            if kind == 'field': self.b[i]['fields'][k] = [v, None]
            elif kind == 'list': self.b[i]['fields'][k] = [v, self.list_id(v)]
            elif kind == 'bool': self.put_bool(i, k, v)
            elif kind == 'key':
                sh = self.new('sensing_keyoptions', i, shadow=True)
                self.b[sh]['fields']['KEY_OPTION'] = [v if isinstance(v, str) and not isinstance(v, Var) else 'space', None]
                self.menu_in(i, k, v, sh)
            else: self.put(i, k, v, kind)
        return i

    def menu_in(self, i, k, v, sh):
        if isinstance(v, Var): self.b[i]['inputs'][k] = [3, [12, str(v), self.var_id(v)], sh]
        elif isinstance(v, str): self.b[i]['inputs'][k] = [1, sh]
        else: self.b[i]['inputs'][k] = [3, self.build(v, i), sh]

    # ----------------------------------------------------------- expressions
    def expr(self, s):
        self.tk, self.p = tokenize(s), 0
        e = self.or_()
        if self.p < len(self.tk): raise SyntaxError('leftover tokens in: ' + s)
        return e

    def exprs(self, s):
        self.tk, self.p = tokenize(s), 0
        out = []
        while self.p < len(self.tk):
            out.append(self.or_())
            if self.p < len(self.tk): self.take(',')
        return out

    def peek(self): return self.tk[self.p] if self.p < len(self.tk) else (None, None)

    def take(self, v=None):
        t = self.peek()
        if v is not None and (t[1] != v or t[0] == 'str'): raise SyntaxError(f'expected {v}, got {t[1]}')
        self.p += 1
        return t

    def isop(self, *ops): return self.peek()[0] == 'op' and self.peek()[1] in ops

    def or_(self):
        a = self.and_()
        while self.peek() == ('name', 'or'):
            self.take(); a = ('operator_or', [('OPERAND1', a, 'bool'), ('OPERAND2', self.and_(), 'bool')])
        return a

    def and_(self):
        a = self.not_()
        while self.peek() == ('name', 'and'):
            self.take(); a = ('operator_and', [('OPERAND1', a, 'bool'), ('OPERAND2', self.not_(), 'bool')])
        return a

    def not_(self):
        if self.peek() == ('name', 'not'):
            self.take(); return ('operator_not', [('OPERAND', self.not_(), 'bool')])
        return self.cmp()

    def cmp(self):
        a = self.sum()
        if self.isop('==', '!=', '<', '>', '<=', '>='):
            op = self.take()[1]; b = self.sum()
            base = {'==': 'equals', '!=': 'equals', '<': 'lt', '>=': 'lt', '>': 'gt', '<=': 'gt'}[op]
            e = ('operator_' + base, [('OPERAND1', a, TXT), ('OPERAND2', b, TXT)])
            return ('operator_not', [('OPERAND', e, 'bool')]) if op in ('!=', '<=', '>=') else e
        return a

    def sum(self):
        a = self.mul()
        while self.isop('+', '-'):
            op = 'operator_add' if self.take()[1] == '+' else 'operator_subtract'
            a = (op, [('NUM1', a, NUM), ('NUM2', self.mul(), NUM)])
        return a

    def mul(self):
        a = self.unary()
        while self.isop('*', '/', '%'):
            op = {'*': 'multiply', '/': 'divide', '%': 'mod'}[self.take()[1]]
            a = ('operator_' + op, [('NUM1', a, NUM), ('NUM2', self.unary(), NUM)])
        return a

    def unary(self):
        if self.isop('-'):
            self.take()
            if self.peek()[0] == 'num': return Str('-' + self.take()[1])
            return ('operator_subtract', [('NUM1', Str('0'), NUM), ('NUM2', self.unary(), NUM)])
        return self.atom()

    def atom(self):
        k, v = self.take()
        if k in ('num', 'str'): return Str(v)
        if k == 'op' and v == '(':
            e = self.or_(); self.take(')'); return e
        if k != 'name': raise SyntaxError(f'unexpected {v}')
        if v[0] == '$':
            if v[1:] not in self.args: raise SyntaxError(f'unknown argument {v}')
            return ('argument_reporter_boolean' if self.args[v[1:]] else 'argument_reporter_string_number', [('VALUE', v[1:], 'field')])
        if self.isop('('):
            self.take(); a = []
            while not self.isop(')'):
                a.append(self.or_())
                if not self.isop(')'): self.take(',')
            self.take(')')
            return self.func(v, a)
        if self.isop('['):
            self.take(); i = self.or_(); self.take(']')
            return ('data_itemoflist', [('LIST', v, 'list'), ('INDEX', i, INT)])
        if v == 'true': return ('operator_equals', [('OPERAND1', Str('1'), TXT), ('OPERAND2', Str('1'), TXT)])
        if v == 'false': return ('operator_equals', [('OPERAND1', Str('1'), TXT), ('OPERAND2', Str('0'), TXT)])
        return Var(v)

    def func(self, f, a):
        if f == 'turbowarp': return ('argument_reporter_boolean', [('VALUE', 'is TurboWarp?', 'field')])
        if f in NULLARY and not a: return (NULLARY[f], [])
        if f in MATH: return ('operator_mathop', [('OPERATOR', MATH[f], 'field'), ('NUM', a[0], NUM)])
        if f == 'round': return ('operator_round', [('NUM', a[0], NUM)])
        if f == 'join':
            e = a[-1]
            for x in reversed(a[:-1]): e = ('operator_join', [('STRING1', x, TXT), ('STRING2', e, TXT)])
            return e
        if f == 'letter': return ('operator_letter_of', [('LETTER', a[0], 6), ('STRING', a[1], TXT)])
        if f == 'strlen': return ('operator_length', [('STRING', a[0], TXT)])
        if f == 'contains': return ('operator_contains', [('STRING1', a[0], TXT), ('STRING2', a[1], TXT)])
        if f == 'rand': return ('operator_random', [('FROM', a[0], NUM), ('TO', a[1], NUM)])
        if f == 'len': return ('data_lengthoflist', [('LIST', str(a[0]), 'list')])
        if f == 'has': return ('data_listcontainsitem', [('LIST', str(a[0]), 'list'), ('ITEM', a[1], TXT)])
        if f == 'find': return ('data_itemnumoflist', [('ITEM', a[1], TXT), ('LIST', str(a[0]), 'list')])
        if f == 'all': return ('LISTREP', str(a[0]))
        if f == 'key': return ('sensing_keypressed', [('KEY_OPTION', a[0], 'key')])
        if f == 'costnum': return ('looks_costumenumbername', [('NUMBER_NAME', 'number', 'field')])
        if f == 'costname': return ('looks_costumenumbername', [('NUMBER_NAME', 'name', 'field')])
        raise SyntaxError('unknown function ' + f)

    # ------------------------------------------------------------ statements
    def stack(self, nodes, parent):
        first = prev = None
        k = 0
        while k < len(nodes):
            text, kids, ln, note = nodes[k]
            try:
                if text.startswith('if ') and text.endswith(':'):
                    i = self.new('control_if', prev or parent)
                    self.put_bool(i, 'CONDITION', self.expr(text[3:-1]))
                    self.sub(i, 'SUBSTACK', kids)
                    cur = i
                    while k + 1 < len(nodes) and re.match(r'(elif .*|else):$', nodes[k + 1][0]):
                        k += 1
                        t2, kids2, ln, n2 = nodes[k]
                        self.b[cur]['opcode'] = 'control_if_else'
                        if t2 == 'else:': self.sub(cur, 'SUBSTACK2', kids2); break
                        j = self.new('control_if', cur)
                        self.b[cur]['inputs']['SUBSTACK2'] = [2, j]
                        self.put_bool(j, 'CONDITION', self.expr(t2[5:-1]))
                        self.sub(j, 'SUBSTACK', kids2)
                        if n2: self.comment(j, n2, True)
                        cur = j
                else: i = self.stmt(text, kids, prev or parent)
            except SyntaxError as e:
                if getattr(e, 'where', 0): raise
                e = SyntaxError(f'[{self.t["name"]}{self.tag}] line {ln}: {text}\n    {e}'); e.where = 1
                raise e from None
            if note and i: self.comment(i, note, True)
            if i:
                if prev: self.b[prev]['next'] = i
                else: first = i
                prev = i
            k += 1
        return first

    def sub(self, i, key, kids):
        f = self.stack(kids, i)
        if f: self.b[i]['inputs'][key] = [2, f]

    def stmt(self, s, kids, parent):
        w, _, rest = s.partition(' ')
        rest = rest.strip()
        if s == 'forever:':
            i = self.new('control_forever', parent); self.sub(i, 'SUBSTACK', kids); return i
        if s.endswith(':'):
            h = rest[:-1]
            if w == 'repeat':
                i = self.new('control_repeat', parent); self.put(i, 'TIMES', self.expr(h), 6)
            elif w in ('until', 'while'):
                i = self.new('control_repeat_until', parent); e = self.expr(h)
                self.put_bool(i, 'CONDITION', e if w == 'until' else ('operator_not', [('OPERAND', e, 'bool')]))
            else: raise SyntaxError('unknown header')
            self.sub(i, 'SUBSTACK', kids); return i
        if kids: raise SyntaxError('unexpected indent')
        m = re.match(r'([A-Za-z_][\w.]*)\.(add|clear|del|ins)\((.*)\)$', s)
        if m:
            L, op, a = m.groups(); a = self.exprs(a)
            i = self.new({'add': 'data_addtolist', 'clear': 'data_deletealloflist', 'del': 'data_deleteoflist', 'ins': 'data_insertatlist'}[op], parent)
            self.b[i]['fields']['LIST'] = [L, self.list_id(L)]
            if op == 'add': self.put(i, 'ITEM', a[0])
            if op == 'del': self.put(i, 'INDEX', a[0], INT)
            if op == 'ins': self.put(i, 'ITEM', a[1]); self.put(i, 'INDEX', a[0], INT)
            return i
        m = re.match(r'([A-Za-z_][\w.]*)\((.*)\)$', s)
        if m and m.group(1) in self.procs:
            name = m.group(1); self.used_procs.add(name)
            code, ids, names, kinds, warp = self.procs[name]
            a = self.exprs(m.group(2))
            if len(a) != len(ids): raise SyntaxError(f'{name} needs {len(ids)} inputs, got {len(a)}')
            i = self.new('procedures_call', parent)
            for aid, v, isb in zip(ids, a, kinds):
                if isb: self.put_bool(i, aid, v)
                else: self.put(i, aid, v)
            self.b[i]['mutation'] = dict(tagName='mutation', children=[], proccode=code, argumentids=json.dumps(ids, separators=(',', ':')), warp=warp)
            return i
        m = re.match(r'([A-Za-z_][\w.]*)\[(.+?)\]\s*=(?!=)\s*(.+)$', s)
        if m and m.group(2).count('[') == m.group(2).count(']') or (m := self._setitem(s)):
            L, ix, v = m.groups()
            i = self.new('data_replaceitemoflist', parent)
            self.b[i]['fields']['LIST'] = [L, self.list_id(L)]
            self.put(i, 'INDEX', self.expr(ix), INT); self.put(i, 'ITEM', self.expr(v)); return i
        m = re.match(r'([A-Za-z_][\w.]*)\s*(\+=|-=|=(?!=))\s*(.+)$', s)
        if m:
            n, op, v = m.groups(); e = self.expr(v)
            if isinstance(e, tuple) and e[0] in BOOLOPS: raise SyntaxError('storing a condition in a variable')
            if op == '-=': e = Str('-' + e) if type(e) is Str else ('operator_subtract', [('NUM1', Str('0'), NUM), ('NUM2', e, NUM)])
            i = self.new('data_setvariableto' if op == '=' else 'data_changevariableby', parent)
            self.b[i]['fields']['VARIABLE'] = [n, self.var_id(n)]
            self.put(i, 'VALUE', e, TXT if op == '=' else NUM); return i
        if w in PLAIN and not rest: return self.new(PLAIN[w], parent)
        if w in SIMPLE:
            op, ins = SIMPLE[w]; a = self.exprs(rest)
            if len(a) != len(ins): raise SyntaxError('wrong number of inputs')
            i = self.new(op, parent)
            for (k, prim), v in zip(ins, a): self.put(i, k, v, prim)
            return i
        if w == 'waituntil':
            i = self.new('control_wait_until', parent); self.put_bool(i, 'CONDITION', self.expr(rest)); return i
        if w in MENU:
            op, k, sop, sf = MENU[w]; e = self.expr(rest)
            i = self.new(op, parent); sh = self.new(sop, i, shadow=True)
            self.b[sh]['fields'][sf] = [str(e) if type(e) is Str else self.default_menu(w), None]
            self.menu_in(i, k, e, sh); return i
        if w in ('bc', 'bcw'):
            e = self.expr(rest); i = self.new('event_broadcast' if w == 'bc' else 'event_broadcastandwait', parent)
            if type(e) is not Str:
                nm = 'onUpdate'; self.menu_cast = True
                pr = [11, nm, self.P.cast(nm)]
                self.b[i]['inputs']['BROADCAST_INPUT'] = [3, [12, str(e), self.var_id(e)] if isinstance(e, Var) else self.build(e, i), pr]
            else:
                self.P.sent.setdefault(str(e), self.t['name'])
                self.b[i]['inputs']['BROADCAST_INPUT'] = [1, [11, str(e), self.P.cast(e)]]
            return i
        if w in ('effect', 'changeeffect'):
            n, _, v = rest.partition(' ')
            i = self.new('looks_seteffectto' if w == 'effect' else 'looks_changeeffectby', parent)
            self.b[i]['fields']['EFFECT'] = [n.upper(), None]
            self.put(i, 'VALUE' if w == 'effect' else 'CHANGE', self.expr(v), NUM); return i
        if w == 'pitch':
            i = self.new('sound_seteffectto', parent); self.b[i]['fields']['EFFECT'] = ['PITCH', None]
            self.put(i, 'VALUE', self.expr(rest), NUM); return i
        if s in ('front', 'back'):
            i = self.new('looks_gotofrontback', parent); self.b[i]['fields']['FRONT_BACK'] = [s, None]; return i
        if w == 'backward':
            i = self.new('looks_goforwardbackwardlayers', parent); self.b[i]['fields']['FORWARD_BACKWARD'] = ['backward', None]
            self.put(i, 'NUM', self.expr(rest), INT); return i
        if w == 'rotstyle':
            i = self.new('motion_setrotationstyle', parent); self.b[i]['fields']['STYLE'] = [json.loads(rest), None]; return i
        if s == 'clone':
            i = self.new('control_create_clone_of', parent); sh = self.new('control_create_clone_of_menu', i, shadow=True)
            self.b[sh]['fields']['CLONE_OPTION'] = ['_myself_', None]; self.b[i]['inputs']['CLONE_OPTION'] = [1, sh]; return i
        if w == 'stop' and rest in ('this', 'other', 'all'):
            opt = {'this': 'this script', 'other': 'other scripts in sprite', 'all': 'all'}[rest]
            i = self.new('control_stop', parent); self.b[i]['fields']['STOP_OPTION'] = [opt, None]
            self.b[i]['mutation'] = dict(tagName='mutation', children=[], hasnext='true' if rest == 'other' else 'false'); return i
        if w == 'pencolor':
            i = self.new('pen_setPenColorToColor', parent); e = self.expr(rest)
            self.put(i, 'COLOR', e, 9)
            if type(e) is not Str: self.b[i]['inputs']['COLOR'][2] = [9, '#ffffff']
            return i
        raise SyntaxError('unknown statement')

    def _setitem(self, s):
        """L[expr with [brackets]] = v"""
        m = re.match(r'([A-Za-z_][\w.]*)\[', s)
        if not m: return None
        d, p = 1, m.end()
        while p < len(s) and d:
            d += (s[p] == '[') - (s[p] == ']'); p += 1
        r = re.match(r'\s*=(?!=)\s*(.+)$', s[p:])
        if not r: return None
        L, ix, v = m.group(1), s[m.end():p - 1], r.group(1)
        return type('M', (), {'groups': lambda self: (L, ix, v)})()

    def default_menu(self, w):
        src = {'costume': self.t['costumes'], 'backdrop': self.P.stage['costumes'], 'play': self.t['sounds']}[w]
        return src[0]['name'] if src else ''

    # ------------------------------------------------------------- top level
    def parse(self):
        lines, notes = [], []
        for ln, raw in enumerate(self.src.split('\n'), 1):
            st = raw.strip()
            if st.startswith('##'): notes.append(st[2:].strip()); continue
            if not st or st.startswith('#'): continue
            q, out = False, ''
            for j, ch in enumerate(raw):       # strip trailing "# ..." notes
                if ch == '"' and (j == 0 or raw[j - 1] != '\\'): q = not q
                if ch == '#' and not q: break
                out += ch
            lines.append((len(out) - len(out.lstrip(' ')), out.strip(), ln, '\n'.join(notes))); notes = []

        def block(i, ind):
            out = []
            while i < len(lines) and lines[i][0] >= ind:
                if lines[i][0] > ind: raise SyntaxError(f'[{self.t["name"]}] line {lines[i][2]}: bad indent: {lines[i][1]}')
                _, text, ln, note = lines[i]; i += 1; kids = []
                if text.endswith(':') and i < len(lines) and lines[i][0] > ind: kids, i = block(i, lines[i][0])
                out.append((text, kids, ln, note))
            return out, i
        return block(0, 0)[0]

    PROC = re.compile(r'proc\s+(\w+)\s*("(?:[^"\\]|\\.)*")?\s*\(([^)]*)\)\s*(warp)?\s*:$')

    def declare(self, text):
        m = re.match(r'(global|local|glist|llist)\s+([\w.]+)\s*(?:=\s*(.+))?$', text)
        if not m: return False
        kind, n, v = m.groups()
        val = json.loads(v) if v else ([] if 'list' in kind else 0)
        if kind == 'global': self.P.add_global(n, val)
        elif kind == 'glist': self.P.add_glist(n, val)
        elif kind == 'local':
            if n in self.P.globals: raise SyntaxError('local hides a global: ' + n)
            i = uid('local', self.t['name'], n); self.lvars[n] = i; self.t['variables'][i] = [n, val]
        else:
            if n in self.P.glists: raise SyntaxError('local list hides a global: ' + n)
            i = uid('llist', self.t['name'], n); self.llists[n] = i; self.t['lists'][i] = [n, val]
        return True

    def run(self):
        nodes = self.parse()
        nodes = [x for x in nodes if not self.declare(x[0])]
        for text, kids, ln, note in nodes:
            m = self.PROC.match(text)
            if not m: continue
            name, label, a, warp = m.groups()
            names = [x.strip() for x in a.split(',') if x.strip()]
            label = json.loads(label) if label else name + ' %s' * len(names)
            kinds = [x == '%b' for x in re.findall(r'%[sb]', label)]
            if len(kinds) != len(names): raise SyntaxError(f'{self.t["name"]} line {ln}: label and inputs differ')
            if name in self.procs: raise SyntaxError(f'{self.t["name"]}: {name} defined twice')
            ids = ['a' + short(k) for k in range(len(names))]
            self.procs[name] = (label, ids, names, kinds, 'true' if warp else 'false')
        for text, kids, ln, note in nodes:
            m = re.match(r'section\s+("(?:[^"\\]|\\.)*")(?:\s+("(?:[^"\\]|\\.)*"))?$', text)
            if m:
                self.sections.append((json.loads(m.group(1)), json.loads(m.group(2) or '""'), [])); continue
            m = self.PROC.match(text)
            if m:
                code, ids, names, kinds, warp = self.procs[m.group(1)]
                top = self.new('procedures_definition', None, top=True)
                pr = self.new('procedures_prototype', top, shadow=True)
                self.b[top]['inputs']['custom_block'] = [1, pr]
                for aid, n, isb in zip(ids, names, kinds):
                    r = self.new('argument_reporter_boolean' if isb else 'argument_reporter_string_number', pr, shadow=True)
                    self.b[r]['fields']['VALUE'] = [n, None]; self.b[pr]['inputs'][aid] = [1, r]
                self.b[pr]['mutation'] = dict(tagName='mutation', children=[], proccode=code, argumentids=json.dumps(ids, separators=(',', ':')), argumentnames=json.dumps(names, separators=(',', ':')),
                                              argumentdefaults=json.dumps(['false' if k else '' for k in kinds]), warp=warp)
                self.args = dict(zip(names, kinds))
            else:
                m = re.match(r'when\s+(\w+)\s*(".*")?\s*:$', text)
                if not m: raise SyntaxError(f'[{self.t["name"]}] line {ln}: expected a script, got: {text}')
                kind, a = m.group(1), json.loads(m.group(2)) if m.group(2) else None
                op = {'flag': 'event_whenflagclicked', 'bc': 'event_whenbroadcastreceived', 'clone': 'control_start_as_clone', 'key': 'event_whenkeypressed'}[kind]
                top = self.new(op, None, top=True)
                if kind == 'bc':
                    self.b[top]['fields']['BROADCAST_OPTION'] = [a, self.P.cast(a)]; self.P.heard.setdefault(a, self.t['name'])
                if kind == 'key': self.b[top]['fields']['KEY_OPTION'] = [a, None]
                self.args = {}
            self.b[top]['x'] = self.b[top]['y'] = 0
            f = self.stack(kids, top)
            self.b[top]['next'] = f
            if note: self.comment(top, note, False)
            if not self.sections: self.sections.append(('', '', []))
            self.sections[-1][2].append(top)
        # list reporters: ('LISTREP', name) becomes the [13, name, id] primitive
        unused = set(self.procs) - self.used_procs
        if unused: print(f'  note: {self.t["name"]}: unused blocks {sorted(unused)}')
        for n in set(self.lvars) | set(self.llists):
            if n not in self.used_locals: print(f'  note: {self.t["name"]}: unused local {n}')
        self.t['_sections'] = self.sections


_put = Compiler.put
def put(self, i, key, e, prim=TXT):
    if isinstance(e, tuple) and e[0] == 'LISTREP':
        self.b[i]['inputs'][key] = [3, [13, e[1], self.list_id(e[1])], [prim, '']]
    else: _put(self, i, key, e, prim)
Compiler.put = put


def compile_sprite(P, t, src):
    c = Compiler(P, t, src); c.run(); return c
