import sys
from dataclasses import dataclass

@dataclass
class Between:
    p: str; q: str; m: str
@dataclass
class Relative:
    p: str; q: str; d: complex

class Location:
    def __init__(self, label=None, pos=None):
        self.label, self.pos = label, pos
    def is_resolved(self): return self.pos is not None

def parse(data):
    t, deps = {}, []
    for line in map(lambda l: l.split(), data.strip().split('\n')):
        label = line[0]
        t.setdefault(label, Location(label=label))
        match line[2]:
            case 'at':
                t[label].pos = complex(*map(int, line[3].split(',')))
            case 'between':
                p, q = line[3], line[5]
                deps.append(Between(p, q, label))
                t.setdefault(p, Location(label=p)); t.setdefault(q, Location(label=q))
            case _:
                base = line[4]
                d = complex(*map(int, line[2].split(',')))
                deps.append(Relative(base, label, d))
                t.setdefault(base, Location(label=base))
    return t, deps

# search solve
def eval_between(p, q, m, loc):
    if loc.label == p.label: loc.pos = 2*m.pos - q.pos
    elif loc.label == q.label: loc.pos = 2*m.pos - p.pos
    else: loc.pos = (p.pos + q.pos) / 2

def eval_relative(p, q, d, loc):
    if loc.label == p.label: loc.pos = q.pos - d
    else: loc.pos = p.pos + d

def solve_loop(t, constraints, target):
    progress = True
    while progress and not t[target].is_resolved():
        progress = False
        for c in constraints:
            locs = [t[c.p], t[c.q], t[c.m]] if isinstance(c, Between) else [t[c.p], t[c.q]]
            unknown = [l for l in locs if not l.is_resolved()]
            if len(unknown) != 1: continue
            if isinstance(c, Between): eval_between(*locs, unknown[0])
            else: eval_relative(*locs, c.d, unknown[0])
            progress = True
    return t[target]

# elimination solver
def var(l): return {l: 1}, 0
def const(v): return {}, v
def add(a, b, k=1):
    terms = dict(a[0])
    for v, c in b[0].items():
        terms[v] = terms.get(v, 0) + k * c
        if terms[v] == 0: del terms[v]
    return terms, a[1] + k * b[1]

def eliminate(t, deps):
    sub = {}
    def norm(e):
        while True:
            hit = next((v for v in e[0] if v in sub), None)
            if hit is None: return e
            terms, k = dict(e[0]), e[0][hit]
            del terms[hit]
            e = add((terms, e[1]), sub[hit], k)
    eqs = []
    for name, loc in t.items():
        if loc.pos is not None: eqs.append(add(var(name), const(loc.pos), -1))
    for c in deps:
        if isinstance(c, Between):
            e = add(add(var(c.p), var(c.q)), var(c.m), -2)
        else:
            e = add(add(var(c.q), var(c.p), -1), const(c.d), -1)
        eqs.append(e)
    bad = 0
    for e in eqs:
        terms, k = norm(e)
        if not terms:
            if k != 0: bad += 1
            continue
        v = next(iter(terms)); coef = terms.pop(v)
        sub[v] = add(({}, 0), (terms, k), -1 / coef)
    return norm, bad


def solve_elim(t, deps, target):
    norm, bad = eliminate(t, deps)
    terms, k = norm(var(target))
    out = k if not terms else None
    return out, bad


def part1(t, deps):
    t, deps = parse(data)
    shovel = solve_loop(t, deps, 'SHOVEL')
    z = shovel.pos
    return f"{int(z.real)},{int(z.imag)}"

def part2(t, deps):
    t, deps = parse(data)
    loc, bad = solve_elim(t, deps, 'X')
    assert bad == 0
    return f"{int(loc.real)},{int(loc.imag)}"

if __name__ == "__main__":
    data = sys.stdin.read()
    t, deps = parse(data)
    
    print(f"Part 1: {part1(t, deps)}")
    print(f"Part 2: {part2(t, deps)}")