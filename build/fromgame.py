"""The charts and facts of the songs, read from the newest copy of the engine in game/.
Used when the original files of the base game are not on this computer."""
import glob, json, os, re, zipfile


class Game:
    def __init__(self, root):
        path = max(glob.glob(f'{root}/game/*.sb3'), key=os.path.getmtime); self.songs = {}
        for t in json.loads(zipfile.ZipFile(path).read('project.json'))['targets']:
            if not t['name'].startswith('Songs//'): continue
            calls = {}
            for b in t['blocks'].values():
                if isinstance(b, dict) and b['opcode'] == 'procedures_call':
                    ids = json.loads(b['mutation']['argumentids']); calls[b['mutation']['proccode'].split()[0]] = [b['inputs'][i][1][1] if i in b['inputs'] else '' for i in ids]
            lists = {n: v for n, v in t['lists'].values()}; song = calls['song']; diff = calls['difficulties']
            self.songs[song[0]] = dict(artist=song[2], bpm=float(song[3]), diffs=diff[0].split(), speeds=[float(x) for x in diff[1].split()], lists=lists)

    def chart(self, song, diff):
        s = self.songs[song]; i = s['diffs'].index(diff); return [str(x) for x in s['lists'][f'chart.{i + 1}']], s['speeds'][i]

    def events(self, song): return [str(x) for x in self.songs[song]['lists']['events']]

    def meta(self, song): s = self.songs[song]; return dict(artist=s['artist'], timeChanges=[dict(bpm=s['bpm'])])
