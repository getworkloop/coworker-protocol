//! Disposable sampled private-dispatch wall intervals. No production plan.
use std::{cell::RefCell, collections::{BTreeMap, HashMap}, rc::Rc, time::Instant};
use super::{eval::Closure, Value};
const RATE: u64 = 32;
struct Stats { samples: u64 }
struct Record {
    id: u64, ordinal: u64, stratum: &'static str, name: Rc<str>, route: &'static str,
    class: &'static str, arity: usize, envelope_ns: u64,
    binding: Option<(u64,u64)>, routing: [Option<(u64,u64)>;2], template: Option<(u64,u64)>,
    admission: Option<(u64,u64)>,
}
struct Phase {
    name: &'static str, origin: Instant, offset: u64, steps: [u64;5],
    entries: u64, aot_attempts: u64, aot_accepted: u64, aot_declined: u64,
    template_attempts:u64,template_successes:u64,template_errors:u64, ordinals: [u64;2], next_id: u64, hints_mismatched: u64,
    names: HashMap<usize,Rc<str>>, _roots: Vec<Rc<Closure>>,
    route_populations:[u64;7],route_reuse_populations:[u64;7], groups: BTreeMap<(Rc<str>, &'static str, &'static str), Stats>, records: Vec<Record>,
}
thread_local! {
    static ACTIVE: RefCell<Option<Phase>> = const { RefCell::new(None) };
    static ENTER: RefCell<u64> = const { RefCell::new(0) };
}
pub(crate) fn begin<'a>(globals: impl Iterator<Item=(&'a Rc<str>, &'a Value)>) {
    let number = ENTER.with(|n| { *n.borrow_mut() += 1; *n.borrow() });
    let (name, rotation) = match number { 2 => ("examine_bell",0), 3 => ("leave_crypt",16), _ => return };
    let base = std::env::var("RBEL_DISPATCH_OFFSET").ok().and_then(|s|s.parse::<u64>().ok()).unwrap_or(0)%RATE;
    let mut aliases: HashMap<usize,Vec<String>> = HashMap::new(); let mut roots=Vec::new();
    for (name,value) in globals { if let Value::Closure(closure)=value {
        aliases.entry(Rc::as_ptr(closure) as usize).or_default().push(name.to_string()); roots.push(closure.clone());
    }}
    let names=aliases.into_iter().map(|(id,mut names)|{names.sort();(id,Rc::from(names.join("|")))}).collect();
    ACTIVE.with(|slot|*slot.borrow_mut()=Some(Phase { name,origin:Instant::now(),offset:(base+rotation)%RATE,
        steps:[0;5],entries:0,aot_attempts:0,aot_accepted:0,aot_declined:0,template_attempts:0,template_successes:0,template_errors:0,ordinals:[0;2],next_id:0,
        hints_mismatched:0,names,_roots:roots,route_populations:[0;7],route_reuse_populations:[0;7],groups:BTreeMap::new(),records:Vec::new() }));
}
pub(crate) fn step(kind:usize) { ACTIVE.with(|s|if let Some(p)=s.borrow_mut().as_mut(){p.steps[kind]+=1;}); }
pub(crate) fn entry() { ACTIVE.with(|s|if let Some(p)=s.borrow_mut().as_mut(){p.entries+=1;}); }
pub(crate) fn aot(kind:usize) { ACTIVE.with(|s|if let Some(p)=s.borrow_mut().as_mut(){match kind{0=>p.aot_attempts+=1,1=>p.aot_accepted+=1,_=>p.aot_declined+=1}}); }

pub(crate) struct Sample<'a> {
    closure: &'a Rc<Closure>, parameters: &'a Value, active: bool, selected: bool, generic: bool, ordinal:u64,id:u64,
    origin:Option<Instant>, arity:usize, state:&'static str, segment_start:Option<u64>,
    binding:Option<(u64,u64)>,routing:[Option<(u64,u64)>;2],routing_len:usize,template:Option<(u64,u64)>,admission:Option<(u64,u64)>,
    envelope:u64, completed:bool, reused:bool, template_attempted:bool, template_error:bool,
}
impl<'a> Sample<'a> {
    pub(crate) fn enter(closure:&'a Rc<Closure>,parameters:&'a Value,generic:bool,arity:usize)->Self {
        let selection=ACTIVE.with(|s|{
            let mut borrowed=s.borrow_mut();let p=borrowed.as_mut()?;let stratum=if generic{0}else{1};
            let ordinal=p.ordinals[stratum];p.ordinals[stratum]+=1;
            let selected=ordinal%RATE==p.offset;let id=p.next_id;if selected{p.next_id+=1;}
            Some((selected,ordinal,id,p.origin))
        });
        let (selected,ordinal,id,origin)=selection.map_or((false,0,0,None),|(a,b,c,d)|(a,b,c,Some(d)));
        Self{closure,parameters,active:selection.is_some(),selected,generic,ordinal,id,origin,arity,state:"not_started",segment_start:None,
            binding:None,routing:[None;2],routing_len:0,template:None,admission:None,envelope:0,completed:false,reused:false,template_attempted:false,template_error:false}
    }
    fn now(&self)->u64 { Instant::now().duration_since(self.origin.unwrap()).as_nanos() as u64 }
    pub(crate) fn binding_start(&mut self){
        self.state="binding";
        if self.selected{
            let a=Instant::now();let b=Instant::now();self.envelope=b.duration_since(a).as_nanos() as u64;
            self.segment_start=Some(self.now());
        }
    }
    fn close_at(&mut self,end:u64){if let Some(start)=self.segment_start.take(){match self.state{
        "binding"=>self.binding=Some((start,end)),"routing"=>{self.routing[self.routing_len]=Some((start,end));self.routing_len+=1;},
        "template"=>self.template=Some((start,end)),"admission"=>self.admission=Some((start,end)),_=>{}
    }}}
    fn transition(&mut self,next:&'static str){
        if self.selected{let end=self.now();self.close_at(end);}
        self.state=next;
        if self.selected{self.segment_start=Some(self.now());}
    }
    pub(crate) fn bound(&mut self,reused:bool){
        if self.selected{let end=self.now();self.close_at(end);}
        self.reused=reused;self.state="routing";
        if self.selected{self.segment_start=Some(self.now());}
    }
    pub(crate) fn template_start(&mut self){self.template_attempted=true;self.transition("template");}
    pub(crate) fn template_end(&mut self,error:bool){
        if self.selected{let end=self.now();self.close_at(end);}
        self.template_error=error;self.state="routing";
        if self.selected{self.segment_start=Some(self.now());}
    }
    pub(crate) fn admission_start(&mut self){self.transition("admission");}
    pub(crate) fn finish(mut self,route:&'static str){self.record(route);self.completed=true;}
    fn record(&mut self,route:&'static str){
        // Stop the clock BEFORE identity lookup, parameter inspection or aggregation.
        if self.selected{let end=self.now();self.close_at(end);}
        if !self.active{return;}
        // Default light mode: no name/parameter work for unsampled calls.
        let class=if self.selected { if self.reused{"lexical_reuse"}else{parameter_class(self.parameters)} }else{"not_inspected"};
        ACTIVE.with(|slot|{let mut borrowed=slot.borrow_mut();let Some(p)=borrowed.as_mut()else{return};
            if self.template_attempted{p.template_attempts+=1;}
            if route=="template_success"{p.template_successes+=1;}
            if route=="template_error"{p.template_errors+=1;}
            if (route=="generic_body")!=self.generic && !route.ends_with("error"){p.hints_mismatched+=1;}
            let route_index=route_index(route);p.route_populations[route_index]+=1;
            if self.reused{p.route_reuse_populations[route_index]+=1;}
            if !self.selected{return;}
            let address=Rc::as_ptr(self.closure) as usize;
            let name=p.names.get(&address).cloned().unwrap_or_else(||Rc::from("<anonymous_private_closure>"));
            p.groups.entry((name.clone(),route,class)).or_insert(Stats{samples:0}).samples+=1;
            p.records.push(Record{id:self.id,ordinal:self.ordinal,stratum:if self.generic{"generic_hint"}else{"prepared_hint"},name,route,class,arity:self.arity,envelope_ns:self.envelope,
                binding:self.binding,routing:self.routing,template:self.template,admission:self.admission});
        });
    }
}
impl Drop for Sample<'_>{fn drop(&mut self){if !self.completed{
    let route=if self.template_error{"template_error"}else{match self.state{"binding"|"not_started"=>"binding_error","template"=>"template_error","admission"=>"admission_error",_=>"routing_error"}};
    self.record(route);self.completed=true;
}}}
const ROUTES:[&str;7]=["generic_body","prepared_control","template_success","binding_error","routing_error","template_error","admission_error"];
fn route_index(route:&str)->usize{match route{"generic_body"=>0,"prepared_control"=>1,"template_success"=>2,"binding_error"=>3,"routing_error"=>4,"template_error"=>5,"admission_error"=>6,_=>unreachable!()}}
fn parameter_class(parameters:&Value)->&'static str{
    let mut cursor=parameters.clone();for _ in 0..128{match cursor{
        Value::Nil=>return "fixed",Value::Symbol(_)=>return "rest",Value::Pair(pair)=>cursor=pair.borrow().1.clone(),_=>return "opaque_parameters",
    }}"bounded_unknown_parameters"
}
fn quote(text:&str)->String{let mut s=String::from("\"");for c in text.chars(){match c{
    '"'=>s.push_str("\\\""),'\\'=>s.push_str("\\\\"),c if(c as u32)<32=>s.push_str(&format!("\\u{:04x}",c as u32)),c=>s.push(c)
}}s.push('"');s}
fn interval(value:Option<(u64,u64)>)->String{value.map_or_else(||"null".into(),|(a,b)|format!("[{},{}]",a,b))}
pub(crate) fn finish()->Option<String>{ACTIVE.with(|slot|slot.borrow_mut().take().map(|p|{
    let end=p.origin.elapsed().as_nanos();
    let groups=p.groups.iter().map(|((name,route,class),s)|format!("{{\"name\":{},\"route\":{},\"class\":{},\"samples\":{}}}",quote(name),quote(route),quote(class),s.samples)).collect::<Vec<_>>().join(",");
    let populations=ROUTES.iter().enumerate().map(|(i,route)|format!("\"{}\":{}",route,p.route_populations[i])).collect::<Vec<_>>().join(",");
    let reused=ROUTES.iter().enumerate().map(|(i,route)|format!("\"{}\":{}",route,p.route_reuse_populations[i])).collect::<Vec<_>>().join(",");
    let records=p.records.iter().map(|r|format!("{{\"id\":{},\"ordinal\":{},\"stratum\":{},\"name\":{},\"route\":{},\"class\":{},\"arity\":{},\"envelope_ns\":{},\"binding\":{},\"routing\":[{}],\"template\":{},\"admission\":{}}}",r.id,r.ordinal,quote(r.stratum),quote(&r.name),quote(r.route),quote(r.class),r.arity,r.envelope_ns,interval(r.binding),r.routing.iter().filter_map(|pair|*pair).map(|(a,b)|format!("[{},{}]",a,b)).collect::<Vec<_>>().join(","),interval(r.template),interval(r.admission))).collect::<Vec<_>>().join(",");
    format!("RBEL_PRIVATE_DISPATCH_V1 {{\"phase\":{},\"end_ns\":{},\"rate\":{},\"offset\":{},\"steps\":[{}],\"private_entries\":{},\"aot_attempts\":{},\"aot_accepted\":{},\"aot_declined\":{},\"template_attempts\":{},\"template_successes\":{},\"template_errors\":{},\"stratum_populations\":[{},{}],\"hint_mismatches\":{},\"light_mode\":true,\"step_counts_enabled\":{},\"route_populations\":{{{}}},\"route_reuse_populations\":{{{}}},\"group_populations\":\"not_collected\",\"groups\":[{}],\"records\":[{}]}}",quote(p.name),end,RATE,p.offset,p.steps.iter().map(u64::to_string).collect::<Vec<_>>().join(","),p.entries,p.aot_attempts,p.aot_accepted,p.aot_declined,p.template_attempts,p.template_successes,p.template_errors,p.ordinals[0],p.ordinals[1],p.hints_mismatched,cfg!(rbel_dispatch_count_steps),populations,reused,groups,records)
}))}
