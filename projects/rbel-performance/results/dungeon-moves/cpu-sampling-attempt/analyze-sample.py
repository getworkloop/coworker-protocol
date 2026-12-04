#!/usr/bin/env python3
"""Conservative offline macOS sample call-tree annotations. Never rewrites raw reports."""
import argparse,collections,json,pathlib,re
p=argparse.ArgumentParser();p.add_argument('report',type=pathlib.Path);p.add_argument('--output-prefix',required=True,type=pathlib.Path);a=p.parse_args()
lines=a.report.read_text(errors='replace').splitlines(); rows=[]; stack=[]; active=False; errors=[]
frame=re.compile(r'^([ +!|:]*)([0-9]+)\s+(.+)$')
for lineno,line in enumerate(lines,1):
 if line.strip()=='Call graph:': active=True;continue
 if active and re.match(r'^(Total number in stack|Sort by top of stack|Binary Images:)',line.strip()):break
 if not active or not line.strip():continue
 m=frame.match(line)
 if not m:
  errors.append({'line':lineno,'reason':'unparsed call graph line','text':line});continue
 depth=len(m[1].expandtabs());count=int(m[2]);symbol=m[3]
 while stack and rows[stack[-1]]['depth']>=depth:stack.pop()
 parent=stack[-1] if stack else None
 row=dict(line=lineno,depth=depth,count=count,symbol=symbol,parent=parent,children=[],raw=line)
 idx=len(rows);rows.append(row)
 if parent is not None:rows[parent]['children'].append(idx)
 stack.append(idx)
idle=re.compile(r'(?<![A-Za-z])(__(?:select|poll|read_nocancel|kevent|psynch_cvwait)|(?:select|poll|kevent|mach_msg2?_trap|__semwait_signal))(?![A-Za-z])')
lock=re.compile(r'ulock_wait|mutex.*lock|os_unfair_lock|psynch_mutexwait')
def tag(chain):
 if idle.search(chain):return 'IDLE_BLOCKING_EXCLUDED'
 if lock.search(chain):return 'LOCK_WAIT_RETAINED'
 if re.search(r'malloc|calloc|realloc|free|alloc::|drop_in_place|Rc<|dealloc',chain):return 'MEMORY_MANAGEMENT'
 if re.search(r'HashMap|hashbrown|lookup_symbol',chain):return 'LOOKUP'
 if re.search(r'public_plan|prepare_public|macroexpand|compile_',chain):return 'COMPILER_MACRO'
 if re.search(r'run_machine|applyf|applylit|destructure|Evaluator|eval::|resume',chain):return 'EVALUATOR_DISPATCH'
 if re.search(r'memcpy|memmove',chain):return 'MEMORY_COPY'
 return 'UNKNOWN_ACTIVE_CANDIDATE'
totals=collections.Counter()
for i,r in enumerate(rows):
 exclusive=r['count']-sum(rows[j]['count'] for j in r['children'])
 if exclusive<0:errors.append({'line':r['line'],'reason':'child counts exceed parent'})
 chain=[];j=i
 while j is not None:chain.append(rows[j]['symbol']);j=rows[j]['parent']
 r['thread_root']=chain[-1];r['exclusive_samples']=exclusive;r['tag']=tag('\n'.join(reversed(chain)))
 if exclusive>0:totals[r['tag']]+=exclusive
if not rows:errors.append({'reason':'no parsed call graph'})
a.output_prefix.parent.mkdir(parents=True,exist_ok=True)
a.output_prefix.with_suffix('.annotated.json').write_text(json.dumps(rows,indent=2)+'\n')
a.output_prefix.with_suffix('.summary.json').write_text(json.dumps(dict(report=str(a.report.resolve()),trusted_tree_accounting=not errors,errors=errors,category_exclusive_sample_counts=dict(totals) if not errors else None,excluded_tag='IDLE_BLOCKING_EXCLUDED',units='sample tree counts; not CPU milliseconds or benchmark latency',note='All thread roots retained. Tags are heuristic; unknown frames remain visible. Raw report authoritative.'),indent=2)+'\n')
raise SystemExit(1 if errors else 0)
