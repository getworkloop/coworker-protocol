from pathlib import Path
import subprocess,tarfile,io,importlib.util,json,hashlib,traceback
p=Path(__file__).resolve().parent;root=p/'source';root.mkdir(exist_ok=True)
a=subprocess.run(['git','archive','2eaf829'],check=True,stdout=subprocess.PIPE).stdout
with tarfile.open(fileobj=io.BytesIO(a)) as t:t.extractall(root,filter='data')
script=root/'coworkers/rbel-bootstrap/compile_bel.py';spec=importlib.util.spec_from_file_location('frozen_compile_bel',script);m=importlib.util.module_from_spec(spec);spec.loader.exec_module(m)
text=(root/'areas/rbel/bootstrap-patterns.bel').read_text();marker='(def host-expand-pattern-fn ';form=m.parse(iter(m.tokens(text[text.index(marker):])));_,name,params,body=form
(p/'original-definition.bel').write_text(text[text.index(marker):text.index('\n\n(set bootstrap-primitives',text.index(marker))]+'\n')
# No source changes: use the existing general Lower with a live named fallback.
m.fallback=m.fallback|{'host-fresh-name'}
try:
 lower=m.Lower(name,params);rendered='\n'.join(lower.render(body))+'\n';assert 'evaluator.runtime_call("host-fresh-name"' in rendered;assert 'evaluator.runtime_call("host-pattern-bind"' in rendered;assert 'bootstrap_expand_fn(evaluator' in rendered
 (p/'rendered-host-expand-pattern-fn.rs').write_text(rendered)
 status=dict(generator_render_success=True,unchanged_body=True,existing_Lower=True,live_fallbacks=['host-fresh-name','host-pattern-bind'],direct_compiled_helpers=['bootstrap-parameter-list-p','bootstrap-expand-fn'],native_compile_or_runtime_tested=False)
except Exception:
 (p/'generator-failure.txt').write_text(traceback.format_exc());raise
(p/'generator-preflight.json').write_text(json.dumps(status,indent=2)+'\n')
# An independent source-shape oracle for the one selected required pair pattern only.
def render(v):return '('+' '.join(map(render,v))+')' if isinstance(v,list) else v
def bind(pat,value,body):
 if pat==[]:return ['if',value,"(err 'overargs)",body]
 if isinstance(pat,str):return [['rbel-closure',[pat],body],value]
 head,*rest=pat;tail=bind(rest,['cdr',value],body)
 return ['if',['id',['type',value],"'pair"],bind(head,['car',value],tail),"(err 'underargs)"]
shapes=[('empty','nil','nil'),('one',"'(x)",'(x)'),('two',"'(x y)",'(x y)'),('dotted',"'(x . rest)",'(x . rest)'),('rest',"'args",'args')]
fixture='# Prepared direct private fn transformers\n\n';ids=[]
for label,operand,expected_params in shapes:
 for helper in ['host-expand-pattern-fn','bootstrap-expand-fn']:
  ident=helper+'-'+label;ids.append(ident)
  fixture+=f'''```rbel id={ident} example timing=closure calls=100
((let parameters {operand}
   (let body '(cons x nil)
     (let proof ({helper} parameters body)
       (if (and (id (car proof) 'rbel-closure)
                (id (cadr proof) parameters)
                (id (caddr proof) body)
                (no (cdr (cdr (cdr proof)))))
           (fn () ({helper} parameters body))
           (err 'transformer-sharing-or-shape-failure))))))
=> (rbel-closure {expected_params} (cons x nil))
```

'''
expected=render(['rbel-closure','rbel/arguments',bind([['x']], 'rbel/arguments',['cons','x','nil'])])
fixture+=f'''```rbel id=host-expand-pattern-fn-destructuring example timing=closure calls=100
((let parameters '((x))
   (let body '(cons x nil)
     (let proof (host-expand-pattern-fn parameters body)
       (if (and (id (car proof) 'rbel-closure)
                (id (cadr proof) 'rbel/arguments)
                (host-pattern-contains body proof))
           (fn () (host-expand-pattern-fn parameters body))
           (err 'destructuring-body-sharing-failure))))))
=> {expected}
```
''';ids.append('host-expand-pattern-fn-destructuring')
direct = "\n```rbel id=host-expand-pattern-fn-one-direct example timing=closure calls=100\n(host-expand-pattern-fn '(x) '(cons x nil))\n=> (rbel-closure (x) (cons x nil))\n```\n\n```rbel id=bootstrap-expand-fn-one-direct example timing=closure calls=100\n(bootstrap-expand-fn '(x) '(cons x nil))\n=> (rbel-closure (x) (cons x nil))\n```\n"
fixture = fixture.replace('# Prepared direct private fn transformers\n\n', '# Prepared direct private fn transformers\n\n' + direct + '\n', 1)
ids = ['host-expand-pattern-fn-one-direct', 'bootstrap-expand-fn-one-direct'] + ids
(p/'transformers.rbel.md').write_text(fixture);(root/'areas/rbel/host-fn-probes.rbel.md').write_text(fixture)
(p/'provenance.json').write_text(json.dumps(dict(source_revision='2eaf829',prepared_only=True,cases=ids,calls=100,private_timing='closure',no_stationary_public_ast_evaluation=True),indent=2)+'\n')
print(json.dumps(status,indent=2))
