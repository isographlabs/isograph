"""Compare two built Pico ESM bundles in fresh processes, alternating engine order."""
import argparse
import csv
import json
import math
from pathlib import Path
import random
from statistics import mean
import subprocess

parser = argparse.ArgumentParser()
parser.add_argument('baseline', type=Path)
parser.add_argument('candidate', type=Path)
parser.add_argument('output', type=Path)
parser.add_argument('scenarios', nargs='*', default=['fixed-1','fixed-4','fixed-16','chain-12','conditional','fanout'])
parser.add_argument('--pairs', type=int, default=10)
args = parser.parse_args()
workload = Path(__file__).with_name('workload.mjs')
args.output.mkdir(parents=True, exist_ok=True)
with (args.output/'pairs.csv').open('x') as raw:
    writer=csv.writer(raw)
    writer.writerow(['scenario','pair','first','inline_ns','declared_ns'])
    for scenario in args.scenarios:
        ratios=[]
        for index in range(args.pairs):
            pair=[('inline',args.baseline),('declared',args.candidate)]
            if index%2: pair.reverse()
            times={}
            for mode,bundle in pair:
                times[mode]=json.loads(subprocess.check_output(['node',str(workload),str(bundle.resolve()),mode,scenario]))
            writer.writerow([scenario,index+1,pair[0][0],times['inline'],times['declared']])
            raw.flush()
            ratios.append(math.log(times['declared']/times['inline']))
        rng=random.Random(1027)
        distribution=sorted(mean(rng.choices(ratios,k=len(ratios))) for _ in range(10000))
        result=[round(100*math.expm1(x),2) for x in [mean(ratios),distribution[249],distribution[9749]]]
        print(scenario,*result,flush=True)
