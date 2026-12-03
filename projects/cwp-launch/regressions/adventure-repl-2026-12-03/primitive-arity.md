# Text adventures: REPL dogfood

Real REPL, stock Dungeon Crawler and custom-coworker Pocket Monsters, with live Codex.

## startup (49.648 seconds)

Observed:

````text
warning: function `install_runtime_blocks` is never used
  --> /Users/randallb/Library/Application Support/Workloop/workspaces/90630938-7351-452a-bf36-efe824c0511d/files/coworkers/rbel-bootstrap/document.rs:69:15
   |
69 | pub(super) fn install_runtime_blocks(evaluator: &mut Evaluator, name: &'static str) -> Result<(), String> {
   |               ^^^^^^^^^^^^^^^^^^^^^^
   |
   = note: `#[warn(dead_code)]` (part of `#[warn(unused)]`) on by default

warning: function `start_bel` is never used
  --> /Users/randallb/Library/Application Support/Workloop/workspaces/90630938-7351-452a-bf36-efe824c0511d/files/coworkers/rbel-bootstrap/document.rs:83:15
   |
83 | pub(super) fn start_bel(evaluator: &mut Evaluator, source: &str) -> Result<(), String> {
   |               ^^^^^^^^^

warning: function `read_forms` is never used
   --> /Users/randallb/Library/Application Support/Workloop/workspaces/90630938-7351-452a-bf36-efe824c0511d/files/coworkers/rbel-bootstrap/document.rs:357:15
    |
357 | pub(super) fn read_forms(source: &str, origin: Option<Rc<Source>>,
    |               ^^^^^^^^^^

warning: function `check_examples_inner` is never used
   --> /Users/randallb/Library/Application Support/Workloop/workspaces/90630938-7351-452a-bf36-efe824c0511d/files/coworkers/rbel-bootstrap/document.rs:392:4
    |
392 | fn check_examples_inner(
    |    ^^^^^^^^^^^^^^^^^^^^

warning: function `check_example_block` is never used
   --> /Users/randallb/Library/Application Support/Workloop/workspaces/90630938-7351-452a-bf36-efe824c0511d/files/coworkers/rbel-bootstrap/document.rs:412:4
    |
412 | fn check_example_block(evaluator: &mut Evaluator, body: &str, line: usize, name: Option<&str>) -> Result<(), String> {
    |    ^^^^^^^^^^^^^^^^^^^

warning: methods `start_bel` and `install_reader` are never used
   --> /Users/randallb/Library/Application Support/Workloop/workspaces/90630938-7351-452a-bf36-efe824c0511d/files/coworkers/rbel-bootstrap/eval.rs:252:8
    |
218 | impl Evaluator {
    | -------------- methods in this implementation
...
252 |     fn start_bel(&mut self) -> Result<()> {
    |        ^^^^^^^^^
...
340 |     pub(super) fn install_reader(&mut self) -> Result<()> {
    |                   ^^^^^^^^^^^^^^

warning: associated functions `bootstrap_core` and `bootstrap` are never used
   --> /Users/randallb/Library/Application Support/Workloop/workspaces/90630938-7351-452a-bf36-efe824c0511d/files/coworkers/rbel-bootstrap/base.rs:488:29
    |
487 | impl Evaluator {
    | -------------- associated functions in this implementation
488 |     pub(in super::super) fn bootstrap_core(document: Document) -> Result<Self> {
    |                             ^^^^^^^^^^^^^^
...
569 |     pub(super) fn bootstrap(document: Document) -> Result<Self> {
    |                   ^^^^^^^^^

warning: function `rbel_repl_word_span_symbol` is never used
    --> /tmp/rbel-images.DmJNqoDA/compiled.rs:4543:4
     |
4543 | fn rbel_repl_word_span_symbol(evaluator: &mut Evaluator, args: &[Value]) -> Result<Value> {
     |    ^^^^^^^^^^^^^^^^^^^^^^^^^^

warning: function `symbol_span_fallback` is never used
    --> /tmp/rbel-images.DmJNqoDA/compiled.rs:4566:4
     |
4566 | fn symbol_span_fallback(evaluator: &mut Evaluator, args: &[Value]) -> Result<Value> {
     |    ^^^^^^^^^^^^^^^^^^^^

warning: method `collect_numeric` is never used
  --> /Users/randallb/Library/Application Support/Workloop/workspaces/90630938-7351-452a-bf36-efe824c0511d/files/coworkers/rbel-bootstrap/library.rs:50:19
   |
49 | impl Evaluator {
   | -------------- method in this implementation
50 |     pub(crate) fn collect_numeric(&self, form: &Value, definitions: &mut Vec<Value>) {
   |                   ^^^^^^^^^^^^^^^

warning: method `pure_public_closure` is never used
   --> /Users/randallb/Library/Application Support/Workloop/workspaces/90630938-7351-452a-bf36-efe824c0511d/files/coworkers/rbel-bootstrap/closure_regions.rs:399:19
    |
296 | impl Evaluator {
    | -------------- method in this implementation
...
399 |     pub(super) fn pure_public_closure(&mut self, source: &Value, globe: &Value) -> Option<Value> {
    |                   ^^^^^^^^^^^^^^^^^^^

warning: function `characters` is never used
   --> /Users/randallb/Library/Application Support/Workloop/workspaces/90630938-7351-452a-bf36-efe824c0511d/files/coworkers/rbel-bootstrap/streams.rs:273:15
    |
273 | pub(super) fn characters() -> Value {
    |               ^^^^^^^^^^

warning: 12 warnings emitted

```rbel example
rbel example> 
````

## load_both_play_guides (55.35 seconds)

Submitted:

````text
```
```rbel code
(load "areas/cwp/text-adventuring/play-dungeon-crawler.rbel.md")
(load "areas/cwp/text-adventuring/play-pocket-monsters.rbel.md")
```
```rbel example
(map car (std/field (car dungeon-crawler/graph) 'bindings))
(map car (std/field (car pocket-monster/graph) 'bindings))

````

Observed:

````text
rbel example> ```
```rbel code
(load "areas/cwp/text-adventuring/play-dungeon-crawler.rbel.md")
(load "areas/cwp/text-adventuring/play-pocket-monsters.rbel.md")
```
```rbel example
(map car (std/field (car dungeon-crawler/graph) 'bindings))
(map car (std/field (car pocket-monster/graph) 'bindings))
```
```rbel code
(load "areas/cwp/text-adventuring/play-dungeon-crawler.rbel.md")
(load "areas/cwp/text-adventuring/play-pocket-monsters.rbel.md")
```
```rbel example
(map car (std/field (car dungeon-crawler/graph) 'bindings))
(map car (std/field (car pocket-monster/graph) 'bindings))

nil
nil
=> (you gm roller)
=> (you gm roller monsterGM)
rbel example> 
````

## dungeon_live_opening (8.212 seconds)

Submitted:

````text
(dungeon-crawler/move "Let's play. I am Mira, and I carry a torch and a rope.")

````

Observed:

````text
rbel example> (dungeon-crawler/move "Let's play. I am Mira, and I carry a torch and a rope.")
"I(dungeon-crawler/move "Let's play. I am Mira, and I carry a torch and a rope.")

err> ¦too many arguments to bootstrap primitive¦
rbel example> 
````

Stopped: REPL evaluation failed in dungeon_live_opening
