"""Summarize MOONVEIL_TRACE_FRAMES=1 --exit-after wallpaper traces.

Run with the trace directory and a separate report directory as arguments.
Each case has a .log (stderr) and a .out (stdout). No third-party packages.
"""
import csv
import argparse
import math
from pathlib import Path
from statistics import mean, median
from collections import Counter

REEFS = ('Lagoon', 'Ember', 'Moonveil', 'Abyss', 'Pacific', 'Kelp', 'Ruins')
CASES = ('Pacific-replay', *REEFS)
WARMUP_MS = 5000
TARGET = 1000 / 60

def pct(series, q):
    return sorted(series)[math.ceil(len(series)*q)-1]

def low(series, divisor):
    # Same definition as the live dock, using all complete samples in this interval.
    n = max(1, len(series)//divisor)
    return 1000/mean(sorted(series, reverse=True)[:n])

def analyze(root, dst, name, resolution='540'):
    raw = (root / (name+'.out')).read_text(encoding='utf-8-sig').splitlines()
    log = (root / (name+'.log')).read_text(encoding='utf-8-sig')
    reef = name.split('-')[0]
    assert any('SUMMARY: mode Wallpaper' in s for s in raw)
    if resolution == '720':
        # --tune supplies the entire pinned profile directly for the 1440p test.
        tune = list(map(int, log.split('Profile reef=')[-1].split('tune=')[1].split()[0].split(',')))
        assert tune[12:15] == [100, 100, 100] and tune[18:25] == [1, 1, 1, 7, 4, 1, 1]
        assert 'Window Class[0,0 2560x1440]' in log or 'swapchain=2560x1440' in log
        assert 'the screen layout changed' not in log
        assert any('window 2560x1440, scene 1280x720' in s for s in raw if s.startswith('SUMMARY:'))
    else:
        assert 'Wallpaper DLSS 5 default: Vivid pre' in log
    assert f'Profile reef={reef} glow=true garden=true life=true' in log
    assert 'DXR 1.1 ready' in log
    size = '1280x720' if resolution == '720' else '960x540'
    costs = [s for s in log.splitlines() if s.startswith('Aquarium cost ')]
    assert costs and all(f'scene={size} rays=2 cap=30' in s for s in costs)
    hz = int(next(s.split()[1] for s in raw if s.startswith('TRACE_HZ ')))
    fields = next(s.split()[1] for s in raw if s.startswith('TRACE_FIELDS ')).split(',')
    rows = [dict(zip(fields, map(float,s[6:].split(',')), strict=True)) for s in raw if s.startswith('TRACE ')]
    assert rows and len(rows)==int(log.split('Wallpaper FG output count=')[-1].split()[0])
    start = rows[0]['submitted']
    samples=[]
    for i,(a,b) in enumerate(zip(rows,rows[1:]),1):
        def ms(ticks):
            return round(ticks*1000/hz,5)
        def stage(label, before):
            return ms(b[label]-b[before]) if b[before] and b[label] else None
        rec = dict(frame=i+1,sec=round(ms(b['submitted']-start)/1000,5),
                   dt_ms=ms(b['submitted']-a['submitted']),
                   interval_due=ms(b['due']-a['due']) if a['due'] and b['due'] else None,
                   late_wake=stage('wake','due'), dispatch=stage('dispatch','wake'),
                   event_loop=stage('enter','dispatch'), copy_queue=stage('copy_done','enter'),
                   marker=stage('present','copy_done'), dxgi=stage('submitted','present'),
                   last_cpu_tail=ms(a['finished']-a['submitted']),
                   last_overrun=ms(max(0,a['finished']-b['due'])) if b['due'] else None,
                   latency=stage('submitted','due'), ready=int(b['ready']), generated=int(b['generated']),
                   stride=int(b['stride']), gpu_sample=b['gpu_ms'], cpu_sample=b['cpu_ms'],
                   reef=REEFS[int(b['reef'])], flags=int(b['effects']))
        samples.append(rec)
    with (dst/(name+'.csv')).open('w',newline='',encoding='utf8') as out:
        writer=csv.DictWriter(out,fieldnames=list(samples[0]))
        writer.writeheader()
        writer.writerows(samples)
    r=[s for s in samples if s['sec']>=WARMUP_MS/1000]
    assert len(r)>3000, (name,len(r))
    dt=[s['dt_ms'] for s in r]
    peak=max(r,key=lambda s:s['dt_ms'])
    stages=['interval_due','late_wake','dispatch','event_loop','copy_queue','marker','dxgi']
    norms={k:median(s[k] for s in r if s[k] is not None) for k in stages}
    def source(s):
        if not s['latency'] or not s['interval_due']:
            return 'Unaligned'
        k=max(stages,key=lambda k:s[k]-norms[k])
        if k in ('dispatch','event_loop') and s['last_overrun']>1.:
            return 'Prior frame'
        return k
    late=[s for s in r if s['dt_ms']>=20]
    flags=Counter(s['flags'] for s in r)
    counts=Counter(s['reef'] for s in r)
    result=dict(name=name, seconds=round(sum(dt)/1000,2), frames=len(r),
         fps=round(1000/mean(dt),2), base=round(1000*(len(r)-sum(s['generated'] for s in r))/sum(dt),2),
         low1=round(low(dt,100),2),low01=round(low(dt,1000),2),
         p99=round(pct(dt,.99),2),p999=round(pct(dt,.999),2),
         max=round(max(dt),2), over20=len(late), over25=sum(t>=25 for t in dt),
         gpu=round(median(s['gpu_sample'] for s in r),2), peak_stage=source(peak),
         missed=sum(not s['ready'] and not s['generated'] for s in r),
         triples=sum(s['stride']==3 for s in r),flags=str(dict(flags)),habitats=str(dict(counts)))
    print(name,'fps',result['fps'],'base',result['base'],'lows',result['low1'],result['low01'],'p99',result['p99'],'max',result['max'],'20+',len(late),'flags',dict(flags),'missed',result['missed'])
    print('  peak',peak['frame'],peak['sec'],source(peak),[round(peak[k] or 0,2) for k in stages],'previous',peak['last_cpu_tail'],'ready',peak['ready'])
    if late:
        print('  20ms+ dominant stages',dict(Counter(map(source,late))))
    return result

def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('--resolution',choices=['540','720'],default='540')
    parser.add_argument('root',type=Path)
    parser.add_argument('dst',type=Path)
    parser.add_argument('cases',nargs='*')
    args = parser.parse_args()
    root,dst = args.root,args.dst
    dst.mkdir(exist_ok=True,parents=True)
    scores=[]
    for name in args.cases or CASES:
        if (root/(name+'.out')).is_file():
            scores.append(analyze(root,dst,name,args.resolution))
    if scores:
        with (dst/'summary.csv').open('w',newline='',encoding='utf8') as out:
            writer=csv.DictWriter(out,fieldnames=list(scores[0]))
            writer.writeheader()
            writer.writerows(scores)

if __name__=='__main__':
    main()
